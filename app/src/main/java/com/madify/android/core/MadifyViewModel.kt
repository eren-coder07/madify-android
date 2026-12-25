package com.madify.android.core

import android.app.ActivityManager
import android.app.Application
import android.content.Context
import android.view.View
import android.webkit.WebChromeClient
import android.webkit.WebView
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.madify.android.browser.BrowserTab
import com.madify.android.browser.MadifyWebViewClient
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.net.URLEncoder
import java.util.UUID

enum class Screen { BROWSER, TABS, SETTINGS, BOOKMARKS, HISTORY, DOWNLOADS }

const val HOME_URL = "about:home"
const val REPO = "eren-coder07/madify-android"
const val APP_VERSION = "1.0.0"

data class MemorySnapshot(val usedMb: Long, val totalMb: Long)

class MadifyViewModel(app: Application) : AndroidViewModel(app) {

    val stores = JsonStores(app)
    val settingsRepo = SettingsRepository(app)
    val settings = settingsRepo.settings.stateIn(viewModelScope, SharingStarted.Eagerly, MadifySettings())

    private val _tabs = MutableStateFlow<List<BrowserTab>>(emptyList())
    val tabs: StateFlow<List<BrowserTab>> = _tabs

    private val _currentId = MutableStateFlow<UUID?>(null)
    val currentId: StateFlow<UUID?> = _currentId

    private val _screen = MutableStateFlow(Screen.BROWSER)
    val screen: StateFlow<Screen> = _screen

    private val _memory = MutableStateFlow(MemorySnapshot(0, 0))
    val memory: StateFlow<MemorySnapshot> = _memory

    private val _pageProgress = MutableStateFlow<Float?>(null)
    val pageProgress: StateFlow<Float?> = _pageProgress

    private val _fullscreenView = MutableStateFlow<View?>(null)
    val fullscreenView: StateFlow<View?> = _fullscreenView

    private val _findOpen = MutableStateFlow(false)
    val findOpen: StateFlow<Boolean> = _findOpen

    private val _findCount = MutableStateFlow(0)
    val findCount: StateFlow<Int> = _findCount

    private val _tick = MutableStateFlow(0L)
    val tick: StateFlow<Long> = _tick

    private val _bookmarks = MutableStateFlow<List<Bookmark>>(emptyList())
    val bookmarks: StateFlow<List<Bookmark>> = _bookmarks

    private val _history = MutableStateFlow<List<HistoryEntry>>(emptyList())
    val history: StateFlow<List<HistoryEntry>> = _history

    private val _updateAvailable = MutableStateFlow<String?>(null)
    val updateAvailable: StateFlow<String?> = _updateAvailable

    val downloader = MadifyDownloader(app)

    private fun currentSettings(): MadifySettings = settings.value

    init {
        _bookmarks.value = stores.loadBookmarks()
        _history.value = stores.loadHistory()
        rebuildNetwork()

        viewModelScope.launch(Dispatchers.Default) {
            while (true) {
                delay(2000)
                updateMemory()
                enforceMemoryLimit()
            }
        }
        viewModelScope.launch(Dispatchers.Default) {
            while (true) {
                delay(1000)
                checkEmbers()
                _tick.value = System.currentTimeMillis()
            }
        }
        viewModelScope.launch {
            settings.collect { rebuildNetwork() }
        }
        viewModelScope.launch {
            settings.first()
            if (currentSettings().sessionRestore) restoreSession() else newHomeTab()
        }
        viewModelScope.launch(Dispatchers.IO) {
            if (currentSettings().updateCheck) checkForUpdate()
        }
    }

    private fun rebuildNetwork() {
        val s = currentSettings()
        downloader.client = DnsProviders.buildClient(DnsProviders.byId(s.dnsProvider), s.dnsCustomUrl)
    }

    // ---------- memory: fire meter + memory limit ----------

    fun updateMemory() {
        val am = getApplication<Application>().getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        val mi = ActivityManager.MemoryInfo()
        am.getMemoryInfo(mi)
        val used = (mi.totalMem - mi.availMem) / (1024L * 1024L)
        val total = mi.totalMem / (1024L * 1024L)
        _memory.value = MemorySnapshot(used, total)
    }

    /** Past the ceiling, tabs you are not looking at go to sleep right away. */
    fun enforceMemoryLimit() {
        val limit = currentSettings().memoryLimitMb
        if (limit <= 0) return
        if (_memory.value.usedMb > limit) sleepOthers()
    }

    // ---------- tabs ----------

    fun newHomeTab() {
        addTab(ember = false, url = null)
    }

    fun addTab(ember: Boolean, url: String?) {
        val t = BrowserTab(isEmber = ember)
        if (ember) t.emberDeadline = System.currentTimeMillis() + currentSettings().emberMinutes * 60_000L
        _tabs.value = _tabs.value + t
        _currentId.value = t.id
        _screen.value = Screen.BROWSER
        if (url != null && url != HOME_URL) loadIn(t, url)
        persistSession()
    }

    /** An Ember tab burns itself after 5 to 60 minutes. */
    fun addEmberTab(minutes: Int = currentSettings().emberMinutes) {
        val t = BrowserTab(isEmber = true)
        t.emberDeadline = System.currentTimeMillis() + minutes.coerceIn(5, 60) * 60_000L
        _tabs.value = _tabs.value + t
        _currentId.value = t.id
        _screen.value = Screen.BROWSER
        persistSession()
    }

    fun removeBookmarkByUrl(url: String) {
        val list = _bookmarks.value.filterNot { it.url == url }
        _bookmarks.value = list
        stores.saveBookmarks(list)
    }

    fun cycleWallpaper() {
        val ids = Wallpapers.ids
        val cur = currentSettings().wallpaperId
        val idx = ids.indexOf(cur)
        val next = ids[(idx + 1).mod(ids.size)]
        viewModelScope.launch { settingsRepo.putString("wallpaper", next) }
    }

    fun translatePage(lang: String) {
        val wv = currentTab()?.webView ?: return
        wv.evaluateJavascript(com.madify.android.browser.Injector.translateJs(lang), null)
    }

    // ---------- settings writers ----------

    fun setSetting(key: String, value: String) =
        viewModelScope.launch { settingsRepo.putString(key, value) }

    fun setSettingInt(key: String, value: Int) =
        viewModelScope.launch { settingsRepo.putInt(key, value) }

    fun setSettingBool(key: String, value: Boolean) =
        viewModelScope.launch { settingsRepo.putBool(key, value) }

    fun setSettingFloat(key: String, value: Float) =
        viewModelScope.launch { settingsRepo.putFloat(key, value) }

    /** Pick your own home page image, like "6 built-in wallpapers or your own image". */
    fun setCustomWallpaper(uri: android.net.Uri) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val app = getApplication<Application>()
                val input = app.contentResolver.openInputStream(uri) ?: return@launch
                val f = java.io.File(app.filesDir, "wallpaper_custom.jpg")
                input.use { i -> f.outputStream().use { i.copyTo(it) } }
                settingsRepo.putString("wallpaper_custom", f.absolutePath)
                settingsRepo.putString("wallpaper", "custom")
            } catch (e: Exception) { }
        }
    }

    fun closeTab(id: UUID) {
        val t = _tabs.value.firstOrNull { it.id == id } ?: return
        if (t.isEmber) t.burnCookies()
        val idx = _tabs.value.indexOf(t)
        val remaining = _tabs.value.filterNot { it.id == id }
        if (remaining.isEmpty()) {
            val fresh = BrowserTab()
            _tabs.value = listOf(fresh)
            _currentId.value = fresh.id
        } else {
            _tabs.value = remaining
            if (_currentId.value == id) {
                _currentId.value = remaining[(idx - 1).coerceAtLeast(0)].id
            }
        }
        viewModelScope.launch(Dispatchers.Main) {
            delay(300)
            t.destroyWebView()
        }
        persistSession()
    }

    fun switchTo(id: UUID) {
        _currentId.value = id
        _screen.value = Screen.BROWSER
        val t = _tabs.value.firstOrNull { it.id == id }
        if (t != null && t.isAsleep) wakeTab(id)
    }

    /** One click on the fire meter puts every other tab to sleep without closing it. */
    fun sleepOthers() {
        val cur = _currentId.value
        for (t in _tabs.value) {
            if (t.id != cur && !t.isAsleep && !isNeverSleep(t.url)) {
                t.webView?.onPause()
                t.isAsleep = true
            }
        }
    }

    fun sleptCount(): Int = _tabs.value.count { it.isAsleep }

    fun sleepTab(id: UUID) {
        val t = _tabs.value.firstOrNull { it.id == id } ?: return
        t.webView?.onPause()
        t.isAsleep = true
    }

    fun wakeTab(id: UUID) {
        val t = _tabs.value.firstOrNull { it.id == id } ?: return
        t.webView?.onResume()
        t.isAsleep = false
    }

    private fun isNeverSleep(url: String): Boolean {
        if (url.isEmpty()) return false
        val host = try { java.net.URI(url).host?.lowercase() ?: return false } catch (e: Exception) { return false }
        val hosts = currentSettings().neverSleepHosts
            .split(",", "\n")
            .map { it.trim().lowercase() }
            .filter { it.isNotEmpty() }
        return hosts.any { host == it || host.endsWith("." + it) }
    }

    private fun checkEmbers() {
        val now = System.currentTimeMillis()
        val expired = _tabs.value.filter { it.isEmber && it.emberDeadline in 1 until now }
        for (t in expired) {
            t.burnCookies()
            val remaining = _tabs.value.filterNot { it.id == t.id }
            _tabs.value = remaining.ifEmpty { listOf(BrowserTab()) }
            if (_currentId.value == t.id) _currentId.value = _tabs.value.first().id
            viewModelScope.launch(Dispatchers.Main) {
                delay(300)
                t.destroyWebView()
            }
        }
        if (expired.isNotEmpty()) persistSession()
    }

    // ---------- navigation ----------

    fun open(screen: Screen) {
        _screen.value = screen
    }

    fun loadIn(tab: BrowserTab, input: String) {
        val target = smartUrl(input)
        if (target.isEmpty()) return
        tab.url = target
        tab.isAsleep = false
        tab.webView?.onResume()
        tab.webView?.loadUrl(target)
        persistSession()
    }

    fun navigate(input: String) {
        val t = currentTab() ?: return
        loadIn(t, input)
    }

    fun goHome() {
        val t = currentTab() ?: return
        t.url = HOME_URL
        refreshTabs()
    }

    fun reload() {
        val t = currentTab() ?: return
        t.webView?.reload()
    }

    fun goBack(): Boolean {
        val wv = currentTab()?.webView ?: return false
        if (wv.canGoBack()) { wv.goBack(); return true }
        return false
    }

    fun goForward() {
        currentTab()?.webView?.goForward()
    }

    fun currentTab(): BrowserTab? = _tabs.value.firstOrNull { it.id == _currentId.value }

    private fun refreshTabs() {
        _tabs.value = _tabs.value.toList()
    }

    fun smartUrl(input: String): String {
        val s = input.trim()
        if (s.isEmpty()) return ""
        if (s.startsWith("about:") || s.startsWith("file:")) return s
        val looksLikeUrl = (s.contains('.') || s.contains(":") ) && !s.contains(' ')
        return if (looksLikeUrl) {
            if (s.startsWith("http://") || s.startsWith("https://")) s else "https://" + s
        } else {
            searchUrl(s)
        }
    }

    private fun enc(q: String) = URLEncoder.encode(q, "UTF-8")

    fun searchUrl(q: String): String = when (currentSettings().searchEngine) {
        "duckduckgo" -> "https://duckduckgo.com/?q=" + enc(q)
        "bing" -> "https://www.bing.com/search?q=" + enc(q)
        "brave" -> "https://search.brave.com/search?q=" + enc(q)
        "startpage" -> "https://www.startpage.com/sp/search?query=" + enc(q)
        else -> "https://www.google.com/search?q=" + enc(q)
    }

    // ---------- webview plumbing ----------

    fun ensureWebView(tab: BrowserTab, context: Context): WebView {
        return tab.ensureWebView(context) { wv ->
            wv.webViewClient = MadifyWebViewClient(
                tab,
                { currentSettings() },
                { title, url -> addHistory(title, url) },
                { _, _ -> refreshTabs() }
            )
            wv.webChromeClient = MadifyChromeClient(tab)
            wv.setFindListener { _, count, done -> if (done) _findCount.value = count }
            tab.onDownload = { url, _, mime ->
                val cookie = try { android.webkit.CookieManager.getInstance().getCookie(url) } catch (e: Exception) { null }
                downloader.start(url, cookie, null)
            }
        }
    }

    fun syncWebViewSettings(wv: WebView) {
        val s = currentSettings()
        val host = try { java.net.URI(wv.url ?: "").host } catch (e: Exception) { null }
        if (host != null) {
            val z = ZoomStore.parse(s.perSiteZoom)[host]
            wv.settings.textZoom = z ?: 100
        }
    }

    fun setSiteZoom(host: String, percent: Int) {
        val map = ZoomStore.parse(currentSettings().perSiteZoom).toMutableMap()
        map[host] = percent
        viewModelScope.launch { settingsRepo.putString("site_zoom", ZoomStore.encode(map)) }
        currentTab()?.webView?.settings?.textZoom = percent
    }

    fun siteZoomOf(host: String): Int = ZoomStore.parse(currentSettings().perSiteZoom)[host] ?: 100

    inner class MadifyChromeClient(private val tab: BrowserTab) : WebChromeClient() {
        override fun onProgressChanged(view: WebView?, newProgress: Int) {
            _pageProgress.value = if (newProgress >= 100) null else newProgress / 100f
        }

        override fun onShowCustomView(view: View?, callback: CustomViewCallback?) {
            _fullscreenView.value = view
        }

        override fun onHideCustomView() {
            _fullscreenView.value = null
        }
    }

    fun exitFullscreen() {
        currentTab()?.webView?.let { wv -> try { wv.evaluateJavascript("document.exitFullscreen&&document.exitFullscreen()", null) } catch (e: Exception) { } }
        _fullscreenView.value = null
    }

    // ---------- find in page ----------

    fun openFind() { _findOpen.value = true }
    fun closeFind() {
        _findOpen.value = false
        _findCount.value = 0
        currentTab()?.webView?.clearMatches()
    }
    fun findNext(forward: Boolean) { currentTab()?.webView?.findNext(forward) }

    // ---------- bookmarks and history ----------

    fun addBookmark(title: String, url: String) {
        val list = _bookmarks.value + Bookmark(UUID.randomUUID().toString(), title, url, System.currentTimeMillis())
        _bookmarks.value = list
        stores.saveBookmarks(list)
    }

    fun removeBookmark(id: String) {
        val list = _bookmarks.value.filterNot { it.id == id }
        _bookmarks.value = list
        stores.saveBookmarks(list)
    }

    fun isBookmarked(url: String): Boolean = _bookmarks.value.any { it.url == url }

    fun addHistory(title: String, url: String) {
        if (_history.value.firstOrNull()?.url == url) return
        val list = listOf(HistoryEntry(UUID.randomUUID().toString(), title, url, System.currentTimeMillis())) + _history.value
        _history.value = list
        stores.saveHistory(list)
    }

    fun clearHistory() {
        _history.value = emptyList()
        stores.clearHistory()
    }

    // ---------- data cleanup ----------

    fun clearCookies() {
        viewModelScope.launch(Dispatchers.Main) {
            try {
                val cm = android.webkit.CookieManager.getInstance()
                cm.removeAllCookies(null)
                cm.flush()
            } catch (e: Exception) { }
        }
    }

    fun clearCache() {
        for (t in _tabs.value) t.webView?.clearCache(true)
        viewModelScope.launch(Dispatchers.IO) {
            getApplication<Application>().cacheDir.resolve("downloads").listFiles()?.forEach { it.delete() }
        }
    }

    // ---------- session restore ----------

    private fun persistSession() {
        val s = currentSettings()
        if (!s.sessionRestore) return
        val saved = _tabs.value
            .filter { !it.isEmber && it.url != HOME_URL && it.url.isNotEmpty() }
            .map { SavedTab(it.url, it.title, it.isEmber, 0L) }
        stores.saveSession(saved)
    }

    private fun restoreSession() {
        val saved = stores.loadSession()
        if (saved.isEmpty()) {
            newHomeTab()
            return
        }
        val tabs = saved.map { BrowserTab(url = it.url, title = it.title) }
        _tabs.value = tabs
        _currentId.value = tabs.firstOrNull()?.id
    }

    fun persistNow() = persistSession()

    // ---------- update check ----------

    fun checkForUpdate() {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val req = okhttp3.Request.Builder()
                    .url("https://api.github.com/repos/" + REPO + "/releases/latest")
                    .header("Accept", "application/vnd.github+json")
                    .build()
                val resp = downloader.client.newCall(req).execute()
                resp.use { r ->
                    val body = r.body?.string() ?: return@use
                    val tag = JSONObject(body).optString("tag_name", "")
                    val ver = tag.removePrefix("v")
                    if (ver.isNotEmpty() && ver != APP_VERSION && ver.toDoubleOrNull() != null) {
                        if (ver.toDouble() > APP_VERSION.toDouble()) {
                            _updateAvailable.value = ver
                        }
                    }
                }
            } catch (e: Exception) { }
        }
    }

    fun dismissUpdate() { _updateAvailable.value = null }

    // ---------- shutdown ----------

    fun shutdown() {
        for (t in _tabs.value) t.destroyWebView()
    }
}
