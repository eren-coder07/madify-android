package com.madify.android.core

import android.content.Context
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.File

@Serializable
data class Bookmark(val id: String, val title: String, val url: String, val createdAt: Long)

@Serializable
data class HistoryEntry(val id: String, val title: String, val url: String, val visitedAt: Long)

@Serializable
data class SavedTab(val url: String, val title: String, val isEmber: Boolean, val emberDeadline: Long)

/** Per-site zoom, stored as a JSON map of host -> textZoom percentage. */
object ZoomStore {
    private val json = Json { ignoreUnknownKeys = true }

    fun parse(s: String): Map<String, Int> = try {
        json.decodeFromString<Map<String, Int>>(s.ifBlank { "{}" })
    } catch (e: Exception) {
        emptyMap()
    }

    fun encode(map: Map<String, Int>): String = try {
        json.encodeToString(map)
    } catch (e: Exception) {
        "{}"
    }
}

/**
 * Bookmarks, history, and session restore. Everything stays in the app's own
 * folder on the device - Madify has no server and collects no usage data.
 */
class JsonStores(context: Context) {

    private val json = Json { ignoreUnknownKeys = true }
    private val dir: File = File(context.filesDir, "data").apply { mkdirs() }
    private val bookmarksFile = File(dir, "bookmarks.json")
    private val historyFile = File(dir, "history.json")
    private val sessionFile = File(dir, "session.json")

    @Synchronized
    fun loadBookmarks(): List<Bookmark> =
        try { if (bookmarksFile.exists()) json.decodeFromString(bookmarksFile.readText()) else emptyList() }
        catch (e: Exception) { emptyList() }

    @Synchronized
    fun saveBookmarks(list: List<Bookmark>) =
        try { bookmarksFile.writeText(json.encodeToString(list)) } catch (e: Exception) { }

    @Synchronized
    fun loadHistory(): List<HistoryEntry> =
        try { if (historyFile.exists()) json.decodeFromString(historyFile.readText()) else emptyList() }
        catch (e: Exception) { emptyList() }

    @Synchronized
    fun saveHistory(list: List<HistoryEntry>) =
        try { historyFile.writeText(json.encodeToString(list.take(2000))) } catch (e: Exception) { }

    @Synchronized
    fun loadSession(): List<SavedTab> =
        try { if (sessionFile.exists()) json.decodeFromString(sessionFile.readText()) else emptyList() }
        catch (e: Exception) { emptyList() }

    @Synchronized
    fun saveSession(list: List<SavedTab>) =
        try { sessionFile.writeText(json.encodeToString(list)) } catch (e: Exception) { }

    @Synchronized
    fun clearHistory() { historyFile.delete() }

    @Synchronized
    fun clearSession() { sessionFile.delete() }
}
