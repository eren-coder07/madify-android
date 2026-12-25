package com.madify.android.core

import android.content.Context
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

private val Context.dataStore by preferencesDataStore(name = "madify_settings")

data class MadifySettings(
    val themeId: String = "fire",
    val themeMode: String = "dark",
    val wallpaperId: String = "crater",
    val wallpaperCustomPath: String = "",
    val adBlockEnabled: Boolean = true,
    val doNotTrack: Boolean = true,
    val darkenSites: Boolean = false,
    val stopAutoplay: Boolean = false,
    val dnsProvider: String = "system",
    val dnsCustomUrl: String = "",
    val memoryLimitMb: Int = 0,
    val emberMinutes: Int = 15,
    val searchEngine: String = "google",
    val sessionRestore: Boolean = true,
    val updateCheck: Boolean = true,
    val showClock: Boolean = true,
    val showGreeting: Boolean = true,
    val showShortcuts: Boolean = true,
    val showBottomButtons: Boolean = true,
    val use24hClock: Boolean = true,
    val compactUi: Boolean = false,
    val interfaceScale: Float = 1.0f,
    val neverSleepHosts: String = "",
    val perSiteZoom: String = ""
)

class SettingsRepository(private val context: Context) {

    private object Keys {
        val THEME = stringPreferencesKey("theme")
        val MODE = stringPreferencesKey("theme_mode")
        val WALLPAPER = stringPreferencesKey("wallpaper")
        val WALLPAPER_CUSTOM = stringPreferencesKey("wallpaper_custom")
        val ADBLOCK = booleanPreferencesKey("adblock")
        val DNT = booleanPreferencesKey("dnt")
        val DARKEN = booleanPreferencesKey("darken")
        val AUTOPLAY = booleanPreferencesKey("autoplay")
        val DNS = stringPreferencesKey("dns")
        val DNS_CUSTOM = stringPreferencesKey("dns_custom")
        val MEMORY_LIMIT = intPreferencesKey("memory_limit")
        val EMBER_MIN = intPreferencesKey("ember_minutes")
        val ENGINE = stringPreferencesKey("search_engine")
        val SESSION = booleanPreferencesKey("session_restore")
        val UPDATE_CHECK = booleanPreferencesKey("update_check")
        val CLOCK = booleanPreferencesKey("show_clock")
        val GREETING = booleanPreferencesKey("show_greeting")
        val SHORTCUTS = booleanPreferencesKey("show_shortcuts")
        val BOTTOM = booleanPreferencesKey("show_bottom")
        val CLOCK24 = booleanPreferencesKey("clock_24h")
        val COMPACT = booleanPreferencesKey("compact")
        val SCALE = floatPreferencesKey("interface_scale")
        val NEVER_SLEEP = stringPreferencesKey("never_sleep")
        val SITE_ZOOM = stringPreferencesKey("site_zoom")
    }

    val settings: Flow<MadifySettings> = context.dataStore.data.map { p ->
        MadifySettings(
            themeId = p[Keys.THEME] ?: "fire",
            themeMode = p[Keys.MODE] ?: "dark",
            wallpaperId = p[Keys.WALLPAPER] ?: "crater",
            wallpaperCustomPath = p[Keys.WALLPAPER_CUSTOM] ?: "",
            adBlockEnabled = p[Keys.ADBLOCK] ?: true,
            doNotTrack = p[Keys.DNT] ?: true,
            darkenSites = p[Keys.DARKEN] ?: false,
            stopAutoplay = p[Keys.AUTOPLAY] ?: false,
            dnsProvider = p[Keys.DNS] ?: "system",
            dnsCustomUrl = p[Keys.DNS_CUSTOM] ?: "",
            memoryLimitMb = p[Keys.MEMORY_LIMIT] ?: 0,
            emberMinutes = p[Keys.EMBER_MIN] ?: 15,
            searchEngine = p[Keys.ENGINE] ?: "google",
            sessionRestore = p[Keys.SESSION] ?: true,
            updateCheck = p[Keys.UPDATE_CHECK] ?: true,
            showClock = p[Keys.CLOCK] ?: true,
            showGreeting = p[Keys.GREETING] ?: true,
            showShortcuts = p[Keys.SHORTCUTS] ?: true,
            showBottomButtons = p[Keys.BOTTOM] ?: true,
            use24hClock = p[Keys.CLOCK24] ?: true,
            compactUi = p[Keys.COMPACT] ?: false,
            interfaceScale = p[Keys.SCALE] ?: 1.0f,
            neverSleepHosts = p[Keys.NEVER_SLEEP] ?: "",
            perSiteZoom = p[Keys.SITE_ZOOM] ?: ""
        )
    }

    suspend fun putString(key: String, value: String) =
        context.dataStore.edit { it[stringPreferencesKey(key)] = value }

    suspend fun putInt(key: String, value: Int) =
        context.dataStore.edit { it[intPreferencesKey(key)] = value }

    suspend fun putBool(key: String, value: Boolean) =
        context.dataStore.edit { it[booleanPreferencesKey(key)] = value }

    suspend fun putFloat(key: String, value: Float) =
        context.dataStore.edit { it[floatPreferencesKey(key)] = value }
}
