package com.madify.android.browser

import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import com.madify.android.core.Blocklist
import com.madify.android.core.MadifySettings
import com.madify.android.core.ZoomStore
import java.io.ByteArrayInputStream

class MadifyWebViewClient(
    private val tab: BrowserTab,
    private val settingsProvider: () -> MadifySettings,
    private val onHistory: (title: String, url: String) -> Unit,
    private val onPageChanged: (title: String, url: String) -> Unit
) : WebViewClient() {

    override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
        if (settingsProvider().adBlockEnabled && Blocklist.isBlocked(request.url.toString())) {
            tab.blockedCount.incrementAndGet()
            return WebResourceResponse("text/plain", "utf-8", ByteArrayInputStream(ByteArray(0)))
        }
        return null
    }

    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
        val uri = request.url
        val scheme = uri.scheme ?: return false
        return when (scheme) {
            "http", "https" -> false
            "mailto", "tel", "sms", "geo", "market", "intent" -> {
                try { view.context.startActivity(Intent(Intent.ACTION_VIEW, uri)) } catch (e: Exception) { }
                true
            }
            else -> true
        }
    }

    override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) {
        tab.url = url
        applyPerSiteZoom(view, url)
        onPageChanged(tab.title, url)
    }

    override fun onPageCommitVisible(view: WebView, url: String) {
        val s = settingsProvider()
        val host = try { Uri.parse(url).host } catch (e: Exception) { null }
        if (s.adBlockEnabled) view.evaluateJavascript(Injector.hideAdsJs(host), null)
        if (s.darkenSites) view.evaluateJavascript(Injector.DARKEN_JS, null)
        if (s.stopAutoplay) view.evaluateJavascript(Injector.STOP_AUTOPLAY_JS, null)
    }

    override fun onPageFinished(view: WebView, url: String) {
        val title = view.title
        if (!title.isNullOrBlank()) tab.title = title
        tab.url = url
        onPageChanged(tab.title, url)
        val host = try { Uri.parse(url).host } catch (e: Exception) { null }
        if (host != null) tab.visitedDomains.add(host)
        if (!tab.isEmber && url.startsWith("http")) {
            onHistory(if (title.isNullOrBlank()) url else title, url)
        }
    }

    override fun onGeolocationPermissionsShowPrompt(origin: String?, callback: android.webkit.GeolocationPermissions.Callback?) {
        callback?.invoke(origin, false, false)
    }

    override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
        // The tab falls asleep instead of taking the whole browser down.
        tab.isAsleep = true
        try { view.destroy() } catch (e: Exception) { }
        tab.webView = null
        return true
    }

    private fun applyPerSiteZoom(view: WebView, url: String) {
        val host = try { Uri.parse(url).host ?: return } catch (e: Exception) { return }
        val map = ZoomStore.parse(settingsProvider().perSiteZoom)
        view.settings.textZoom = map[host] ?: 100
    }
}
