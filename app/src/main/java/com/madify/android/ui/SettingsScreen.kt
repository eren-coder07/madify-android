package com.madify.android.ui

import android.content.Intent
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.madify.android.R
import com.madify.android.core.APP_VERSION
import com.madify.android.core.DnsProviders
import com.madify.android.core.MadifyViewModel
import com.madify.android.core.Themes
import com.madify.android.core.Wallpapers

/** Settings in the spirit of the original: Appearance, Home, Performance, Privacy, DNS, General, About. */
@Composable
fun SettingsScreen(vm: MadifyViewModel) {
    val settings by vm.settings.collectAsState()
    val context = LocalContext.current
    var clearWhat by remember { mutableStateOf<String?>(null) }
    val offLabel = context.getString(R.string.settings_memory_off)

    val wallpaperPicker = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument()
    ) { uri -> if (uri != null) vm.setCustomWallpaper(uri) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .systemBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp)
    ) {
        Text(
            stringResource(R.string.settings_title),
            style = MaterialTheme.typography.titleLarge,
            modifier = Modifier.padding(vertical = 16.dp)
        )

        // ----- Appearance -----
        SectionHeader(stringResource(R.string.settings_appearance))
        Text(
            stringResource(R.string.settings_themes),
            style = MaterialTheme.typography.titleSmall,
            modifier = Modifier.padding(top = 8.dp, bottom = 6.dp)
        )
        Themes.list.chunked(3).forEach { rowThemes ->
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                for (t in rowThemes) {
                    ThemeCard(
                        name = t.name,
                        accent = t.accent,
                        background = t.background,
                        selected = settings.themeId == t.id,
                        modifier = Modifier.weight(1f),
                        onClick = { vm.setSetting("theme", t.id) }
                    )
                }
            }
            RowSpacer()
        }
        RowRadio(
            options = listOf(
                stringResource(R.string.settings_mode_dark) to "dark",
                stringResource(R.string.settings_mode_light) to "light",
                stringResource(R.string.settings_mode_amoled) to "amoled"
            ),
            selected = settings.themeMode,
            onSelect = { vm.setSetting("theme_mode", it) }
        )
        Text(
            stringResource(R.string.settings_wallpaper),
            style = MaterialTheme.typography.titleSmall,
            modifier = Modifier.padding(top = 14.dp, bottom = 6.dp)
        )
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Wallpapers.ids.take(4).forEach { id ->
                WallpaperThumb(
                    id = id,
                    selected = settings.wallpaperId == id,
                    modifier = Modifier.weight(1f),
                    onClick = { vm.setSetting("wallpaper", id) }
                )
            }
        }
        RowSpacer()
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Wallpapers.ids.drop(4).take(3).forEach { id ->
                WallpaperThumb(
                    id = id,
                    selected = settings.wallpaperId == id,
                    modifier = Modifier.weight(1f),
                    onClick = { vm.setSetting("wallpaper", id) }
                )
            }
            WallpaperThumb(
                id = "custom",
                selected = settings.wallpaperId == "custom",
                modifier = Modifier.weight(1f),
                onClick = { wallpaperPicker.launch(arrayOf("image/*")) }
            )
        }
        SliderRow(
            title = stringResource(R.string.settings_interface_scale),
            value = settings.interfaceScale,
            range = 0.9f..1.5f,
            display = { (it * 100).toInt().toString() + "%" },
            onChange = { vm.setSettingFloat("interface_scale", it) }
        )
        SwitchRow(
            stringResource(R.string.settings_compact),
            settings.compactUi
        ) { vm.setSettingBool("compact", it) }

        // ----- Home page -----
        SectionHeader(stringResource(R.string.settings_home))
        SwitchRow(stringResource(R.string.settings_show_clock), settings.showClock) {
            vm.setSettingBool("show_clock", it)
        }
        SwitchRow(stringResource(R.string.settings_show_greeting), settings.showGreeting) {
            vm.setSettingBool("show_greeting", it)
        }
        SwitchRow(stringResource(R.string.settings_show_shortcuts), settings.showShortcuts) {
            vm.setSettingBool("show_shortcuts", it)
        }
        SwitchRow(stringResource(R.string.settings_show_bottom), settings.showBottomButtons) {
            vm.setSettingBool("show_bottom", it)
        }
        SwitchRow(stringResource(R.string.settings_clock_24h), settings.use24hClock) {
            vm.setSettingBool("clock_24h", it)
        }

        // ----- Performance -----
        SectionHeader(stringResource(R.string.settings_performance))
        SliderRow(
            title = stringResource(R.string.settings_memory_limit),
            value = settings.memoryLimitMb.toFloat(),
            range = 0f..4096f,
            display = {
                if (it < 512) offLabel
                else it.toInt().toString() + " MB"
            },
            onChange = { vm.setSettingInt("memory_limit", it.toInt()) }
        )
        Text(
            stringResource(
                R.string.settings_memory_current,
                vm.memory.collectAsState().value.usedMb,
                vm.memory.collectAsState().value.totalMb
            ),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        TextButton(onClick = { vm.sleepOthers() }) {
            Text(stringResource(R.string.settings_sleep_now))
        }
        OutlinedTextField(
            value = settings.neverSleepHosts,
            onValueChange = { vm.setSetting("never_sleep", it) },
            label = { Text(stringResource(R.string.settings_never_sleep)) },
            placeholder = { Text(stringResource(R.string.settings_never_sleep_hint)) },
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 4.dp)
        )

        // ----- Privacy -----
        SectionHeader(stringResource(R.string.settings_privacy))
        SwitchRow(
            stringResource(R.string.settings_adblock),
            settings.adBlockEnabled
        ) { vm.setSettingBool("adblock", it) }
        Text(
            stringResource(R.string.settings_adblock_desc),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        SwitchRow(stringResource(R.string.settings_dnt), settings.doNotTrack) {
            vm.setSettingBool("dnt", it)
        }
        SwitchRow(stringResource(R.string.settings_darken), settings.darkenSites) {
            vm.setSettingBool("darken", it)
        }
        SwitchRow(stringResource(R.string.settings_autoplay), settings.stopAutoplay) {
            vm.setSettingBool("autoplay", it)
        }
        RowButton(stringResource(R.string.settings_clear_history)) { clearWhat = "history" }
        RowButton(stringResource(R.string.settings_clear_cookies)) { clearWhat = "cookies" }
        RowButton(stringResource(R.string.settings_clear_cache)) { clearWhat = "cache" }

        // ----- DNS -----
        SectionHeader(stringResource(R.string.settings_dns))
        Text(
            stringResource(R.string.settings_dns_desc),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        DnsProviders.list.forEach { p ->
            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { vm.setSetting("dns", p.id) }
            ) {
                RadioButton(selected = settings.dnsProvider == p.id, onClick = {
                    vm.setSetting("dns", p.id)
                })
                Text(p.name, style = MaterialTheme.typography.bodyMedium)
            }
        }
        if (settings.dnsProvider == "custom") {
            OutlinedTextField(
                value = settings.dnsCustomUrl,
                onValueChange = { vm.setSetting("dns_custom", it) },
                label = { Text(stringResource(R.string.settings_dns_custom)) },
                singleLine = true,
                modifier = Modifier.fillMaxWidth()
            )
        }
        Text(
            stringResource(R.string.settings_dns_system_hint),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(top = 6.dp)
        )
        TextButton(onClick = {
            try {
                context.startActivity(Intent("android.settings.WIRELESS_SETTINGS"))
            } catch (e: Exception) { }
        }) {
            Text(stringResource(R.string.settings_open_private_dns))
        }

        // ----- General -----
        SectionHeader(stringResource(R.string.settings_general))
        val engines = listOf(
            "google" to "Google", "duckduckgo" to "DuckDuckGo", "bing" to "Bing",
            "brave" to "Brave", "startpage" to "Startpage"
        )
        engines.forEach { (id, name) ->
            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { vm.setSetting("search_engine", id) }
            ) {
                RadioButton(selected = settings.searchEngine == id, onClick = {
                    vm.setSetting("search_engine", id)
                })
                Text(name, style = MaterialTheme.typography.bodyMedium)
            }
        }
        SwitchRow(stringResource(R.string.settings_session_restore), settings.sessionRestore) {
            vm.setSettingBool("session_restore", it)
        }
        SliderRow(
            title = stringResource(R.string.settings_ember_minutes),
            value = settings.emberMinutes.toFloat(),
            range = 5f..60f,
            display = { context.getString(R.string.settings_min, it.toInt()) },
            onChange = { vm.setSettingInt("ember_minutes", it.toInt()) }
        )
        SwitchRow(stringResource(R.string.settings_update_check), settings.updateCheck) {
            vm.setSettingBool("update_check", it)
        }

        // ----- About -----
        SectionHeader(stringResource(R.string.settings_about))
        RowInfo(stringResource(R.string.settings_version), APP_VERSION)
        Text(
            stringResource(R.string.settings_made_by),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(vertical = 4.dp)
        )
        TextButton(onClick = {
            try {
                context.startActivity(
                    Intent(Intent.ACTION_VIEW, android.net.Uri.parse("https://github.com/madriztra/Madify"))
                )
            } catch (e: Exception) { }
        }) {
            Text(stringResource(R.string.settings_open_original))
        }
        TextButton(onClick = {
            try {
                context.startActivity(
                    Intent(Intent.ACTION_VIEW, android.net.Uri.parse("https://github.com/eren-coder07/madify-android"))
                )
            } catch (e: Exception) { }
        }) {
            Text(stringResource(R.string.settings_star))
        }
        BottomPad()
    }

    clearWhat?.let { what ->
        AlertDialog(
            onDismissRequest = { clearWhat = null },
            title = { Text(stringResource(R.string.delete)) },
            text = { Text(stringResource(R.string.confirm_clear)) },
            confirmButton = {
                TextButton(onClick = {
                    when (what) {
                        "history" -> vm.clearHistory()
                        "cookies" -> vm.clearCookies()
                        "cache" -> vm.clearCache()
                    }
                    clearWhat = null
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = {
                TextButton(onClick = { clearWhat = null }) { Text(stringResource(R.string.cancel)) }
            }
        )
    }
}

@Composable
private fun SectionHeader(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.titleMedium,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(top = 20.dp, bottom = 6.dp)
    )
}

@Composable
private fun RowSpacer() = Box(Modifier.height(10.dp))

@Composable
private fun BottomPad() = Box(Modifier.height(40.dp))

@Composable
private fun SwitchRow(title: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.fillMaxWidth()
    ) {
        Text(title, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.weight(1f))
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
private fun SliderRow(
    title: String,
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    display: (Float) -> String,
    onChange: (Float) -> Unit
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        Row {
            Text(title, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.weight(1f))
            Text(display(value), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.primary)
        }
        Slider(value = value, onValueChange = onChange, valueRange = range)
    }
}

@Composable
private fun RowButton(title: String, onClick: () -> Unit) {
    Text(
        text = title,
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(vertical = 10.dp)
    )
}

@Composable
private fun RowInfo(label: String, value: String) {
    Row(modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp)) {
        Text(label, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.weight(1f))
        Text(value, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun RowRadio(options: List<Pair<String, String>>, selected: String, onSelect: (String) -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(vertical = 4.dp)) {
        options.forEach { (label, id) ->
            Surface(
                shape = RoundedCornerShape(50),
                color = if (selected == id) MaterialTheme.colorScheme.primary.copy(alpha = 0.2f)
                else MaterialTheme.colorScheme.surfaceVariant,
                modifier = Modifier.clickable { onSelect(id) }
            ) {
                Text(
                    label,
                    style = MaterialTheme.typography.labelMedium,
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp)
                )
            }
        }
    }
}

@Composable
private fun ThemeCard(
    name: String,
    accent: Color,
    background: Color,
    selected: Boolean,
    modifier: Modifier,
    onClick: () -> Unit
) {
    Surface(
        shape = RoundedCornerShape(10.dp),
        color = background,
        modifier = modifier
            .clickable(onClick = onClick)
            .then(
                if (selected) Modifier.border(2.dp, accent, RoundedCornerShape(10.dp))
                else Modifier.border(1.dp, Color(0x33FFFFFF), RoundedCornerShape(10.dp))
            )
    ) {
        Column(modifier = Modifier.padding(8.dp)) {
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(10.dp)
                    .background(accent, RoundedCornerShape(5.dp))
            )
            Text(
                name,
                style = MaterialTheme.typography.labelSmall,
                color = Color(0xFFF2EDE9),
                modifier = Modifier.padding(top = 6.dp)
            )
        }
    }
}

@Composable
private fun WallpaperThumb(id: String, selected: Boolean, modifier: Modifier, onClick: () -> Unit) {
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier
            .height(70.dp)
            .clickable(onClick = onClick)
            .then(
                if (selected) Modifier.border(2.dp, MaterialTheme.colorScheme.primary, RoundedCornerShape(10.dp))
                else Modifier.border(1.dp, Color(0x33FFFFFF), RoundedCornerShape(10.dp))
            )
    ) {
        val res = wallpaperRes(id)
        if (res != null) {
            Image(
                painter = painterResource(res),
                contentDescription = id,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize()
            )
        } else {
            Box(
                Modifier
                    .fillMaxSize()
                    .background(MaterialTheme.colorScheme.surfaceVariant)
            )
            Text(
                if (id == "custom") stringResource(R.string.settings_wallpaper_custom) else id,
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        if (selected) {
            Icon(
                Icons.Filled.Check,
                null,
                tint = Color.White,
                modifier = Modifier
                    .size(22.dp)
                    .background(Color(0x88000000), CircleShape)
                    .padding(3.dp)
            )
        }
    }
}
