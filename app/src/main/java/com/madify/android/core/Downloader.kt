package com.madify.android.core

import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import androidx.core.app.NotificationCompat
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.net.URLDecoder
import java.util.UUID

enum class DownloadState { QUEUED, RUNNING, PAUSED, DONE, FAILED }

data class DownloadItem(
    val id: String,
    val url: String,
    val fileName: String,
    val state: DownloadState = DownloadState.QUEUED,
    val downloaded: Long = 0,
    val total: Long = -1,
    val speedBps: Long = 0,
    val savedUri: String? = null,
    val error: String? = null
)

/**
 * Download manager with real speed, time left, pause, and resume - like the
 * original Madify. Files land in Downloads/Madify.
 */
class MadifyDownloader(private val context: Context) {

    @Volatile
    var client: OkHttpClient = OkHttpClient()

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val _items = kotlinx.coroutines.flow.MutableStateFlow<List<DownloadItem>>(emptyList())
    val items: kotlinx.coroutines.flow.StateFlow<List<DownloadItem>> = _items

    private class Control {
        @Volatile var paused = false
        @Volatile var cancelled = false
    }

    private val controls = mutableMapOf<String, Control>()
    private var lastTickMs = 0L
    private var lastBytes = 0L

    fun start(url: String, cookieHeader: String?, userAgent: String?) {
        val id = UUID.randomUUID().toString().take(8)
        val fileName = guessFileName(url)
        _items.value = listOf(DownloadItem(id = id, url = url, fileName = fileName)) + _items.value
        ensureChannel()
        val ctl = Control()
        controls[id] = ctl
        val dir = File(context.cacheDir, "downloads").apply { mkdirs() }
        scope.launch {
            try {
                setItem(id) { it.copy(state = DownloadState.RUNNING) }
                val temp = File(dir, "$id.part")
                var from = 0L
                if (temp.exists()) from = temp.length()
                val req = Request.Builder().url(url).header("Range", "bytes=$from-")
                    .apply {
                        cookieHeader?.let { header("Cookie", it) }
                        userAgent?.let { header("User-Agent", it) }
                    }
                    .build()
                val resp = client.newCall(req).execute()
                resp.use { r ->
                    if (!r.isSuccessful) throw IOException("HTTP ${r.code}")
                    val body = r.body ?: throw IOException("empty body")
                    val contentRange = r.headers["content-range"]
                    val full = if (r.code == 206) {
                        contentRange?.substringAfterLast('/')?.toLongOrNull() ?: -1L
                    } else {
                        r.headers["content-length"]?.toLongOrNull() ?: -1L
                    }
                    setItem(id) { it.copy(total = full) }
                    body.byteStream().use { input ->
                        FileOutputStream(temp, from > 0).use { out ->
                            val buf = ByteArray(64 * 1024)
                            lastBytes = from
                            lastTickMs = System.currentTimeMillis()
                            while (true) {
                                if (ctl.cancelled) throw IOException("cancelled")
                                if (ctl.paused) {
                                    setItem(id) { it.copy(state = DownloadState.PAUSED, speedBps = 0) }
                                    while (ctl.paused && !ctl.cancelled) delay(300)
                                    if (ctl.cancelled) throw IOException("cancelled")
                                    setItem(id) { it.copy(state = DownloadState.RUNNING) }
                                }
                                val n = input.read(buf)
                                if (n == -1) break
                                out.write(buf, 0, n)
                                val now = System.currentTimeMillis()
                                val cur = from + temp.length()
                                if (now - lastTickMs > 400) {
                                    val dt = (now - lastTickMs) / 1000.0
                                    val speed = ((cur - lastBytes) / dt).toLong().coerceAtLeast(0)
                                    lastTickMs = now
                                    lastBytes = cur
                                    setItem(id) { it.copy(downloaded = cur, speedBps = speed) }
                                }
                            }
                        }
                    }
                }
                val done = from + temp.length()
                val saved = moveToDownloads(temp, fileName)
                temp.delete()
                setItem(id) { it.copy(state = DownloadState.DONE, downloaded = done, savedUri = saved?.toString(), speedBps = 0) }
            } catch (e: Exception) {
                setItem(id) {
                    it.copy(state = DownloadState.FAILED, speedBps = 0,
                        error = e.message ?: "error")
                }
            } finally {
                controls.remove(id)
            }
        }
    }

    fun pause(id: String) { controls[id]?.paused = true }

    fun resume(id: String) { controls[id]?.paused = false }

    fun remove(id: String) {
        controls[id]?.cancelled = true
        _items.value = _items.value.filterNot { it.id == id }
    }

    fun clearFinished() {
        _items.value = _items.value.filter { it.state == DownloadState.RUNNING || it.state == DownloadState.PAUSED }
    }

    private fun setItem(id: String, f: (DownloadItem) -> DownloadItem) {
        _items.value = _items.value.map { if (it.id == id) f(it) else it }
    }

    private fun moveToDownloads(temp: File, fileName: String): Uri? = try {
        if (Build.VERSION.SDK_INT >= 29) {
            val values = ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, fileName)
                put(MediaStore.MediaColumns.MIME_TYPE, guessMime(fileName))
                put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/Madify")
            }
            val uri = context.contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
                ?: return null
            context.contentResolver.openOutputStream(uri)?.use { os ->
                temp.inputStream().use { it.copyTo(os) }
            }
            uri
        } else {
            val sub = File(
                Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
                "Madify"
            ).apply { mkdirs() }
            val f = File(sub, fileName)
            temp.inputStream().use { i -> f.outputStream().use { i.copyTo(it) } }
            Uri.fromFile(f)
        }
    } catch (e: Exception) {
        null
    }

    private fun ensureChannel() {
        val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        if (nm.getNotificationChannel("downloads") == null) {
            val ch = NotificationChannel("downloads", "Downloads", NotificationManager.IMPORTANCE_LOW)
            nm.createNotificationChannel(ch)
        }
    }

    private fun guessFileName(url: String): String = try {
        val path = url.substringBefore('?').substringAfterLast('/')
        val name = URLDecoder.decode(path.ifEmpty { "download" }, "UTF-8")
            .replace(Regex("[\\\\/:*?\"<>|]"), "_")
        if (name.isBlank() || name == "_") "madify-download.bin" else name
    } catch (e: Exception) {
        "madify-download.bin"
    }

    private fun guessMime(name: String): String {
        val ext = name.substringAfterLast('.', "").lowercase()
        return when (ext) {
            "apk" -> "application/vnd.android.package-archive"
            "pdf" -> "application/pdf"
            "zip" -> "application/zip"
            "mp4" -> "video/mp4"
            "mp3" -> "audio/mpeg"
            "jpg", "jpeg" -> "image/jpeg"
            "png" -> "image/png"
            "gif" -> "image/gif"
            "txt" -> "text/plain"
            "html" -> "text/html"
            else -> "application/octet-stream"
        }
    }
}
