package com.madify.android.browser

import android.annotation.SuppressLint
import android.content.Context
import android.webkit.CookieManager
import android.webkit.WebSettings
import android.webkit.WebStorage
import android.webkit.WebView
import java.util.UUID
import java.util.concurrent.atomic.AtomicInteger

/** A normal tab or an Ember tab: a private tab that burns itself. */
class BrowserTab(
    val id: UUID = UUID.randomUUID(),
    val isEmber: Boolean = false,
    var title: String = "Madify",
    var url: String = HOME_URL,
    val createdAt: Long = System.currentTimeMillis()
) {
    var emberDeadline: Long = 0L
    var isAsleep: Boolean = false
    val visitedDomains = mutableSetOf<String>()
    val blockedCount = AtomicInteger(0)
    var webView: WebView? = null
    var onDownload: ((url: String, contentDisposition: String?, mimeType: String?) -> Unit)? = null

    @SuppressLint("SetJavaScriptEnabled")
    fun ensureWebView(context: Context, configure: (WebView) -> Unit): WebView {
        webView?.let { return it }
        val wv = WebView(context)
        wv.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            builtInZoomControls = true
            displayZoomControls = false
            setSupportZoom(true)
            useWideViewPort = true
            loadWithOverviewMode = true
            mediaPlaybackRequiresUserGesture = true
            mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
            safeBrowsingEnabled = true
            setSupportMultipleWindows(false)
            javaScriptCanOpenWindowsAutomatically = false
            allowFileAccess = false
            allowContentAccess = true
            userAgentString = userAgentString + " Madify/1.0"
        }
        if (isEmber) {
            wv.settings.cacheMode = WebSettings.LOAD_NO_CACHE
            CookieManager.getInstance().setAcceptThirdPartyCookies(wv, false)
        }
        wv.setDownloadListener { url, _, contentDisposition, mimeType, _ ->
            onDownload?.invoke(url, contentDisposition, mimeType)
        }
        configure(wv)
        webView = wv
        return wv
    }

    fun destroyWebView() {
        webView?.let { wv ->
            (wv.parent as? android.view.ViewGroup)?.removeView(wv)
            wv.destroy()
        }
        webView = null
    }

    /**
     * Burn the cookies of the domains this Ember tab visited. Android keeps
     * one global cookie store, so the burn expires only the cookies the tab
     * touched; normal tabs keep their sign-ins.
     */
    fun burnCookies() {
        try {
            val cm = CookieManager.getInstance()
            for (host in visitedDomains) {
                val url = "https://" + host
                val raw = cm.getCookie(url) ?: continue
                for (pair in raw.split("; ")) {
                    val name = pair.substringBefore('=').trim()
                    if (name.isNotEmpty()) {
                        cm.setCookie(url, name + "=; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT; Path=/")
                    }
                }
                try { WebStorage.getInstance().deleteOrigin(url) } catch (e: Exception) { }
            }
            cm.flush()
        } catch (e: Exception) { }
    }

    companion object {
        const val HOME_URL = "about:home"
    }
}
