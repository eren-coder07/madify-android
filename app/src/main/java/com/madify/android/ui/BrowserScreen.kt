package com.madify.android.ui

import android.view.ViewGroup
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material.icons.filled.ArrowForward
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.FindInPage
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.KeyboardArrowUp
import androidx.compose.material.icons.filled.LocalFireDepartment
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.StarBorder
import androidx.compose.material.icons.filled.Tab
import androidx.compose.material.icons.filled.Translate
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import com.madify.android.R
import com.madify.android.browser.BrowserTab
import com.madify.android.browser.Injector
import com.madify.android.core.MadifyViewModel
import com.madify.android.core.Screen

@Composable
fun BrowserScreen(vm: MadifyViewModel) {
    val settings by vm.settings.collectAsState()
    val tabs by vm.tabs.collectAsState()
    val currentId by vm.currentId.collectAsState()
    val memory by vm.memory.collectAsState()
    val progress by vm.pageProgress.collectAsState()
    val findOpen by vm.findOpen.collectAsState()
    val findCount by vm.findCount.collectAsState()
    val fullscreen by vm.fullscreenView.collectAsState()
    val update by vm.updateAvailable.collectAsState()

    val tab = tabs.firstOrNull { it.id == currentId }
    val context = LocalContext.current
    val keyboard = LocalSoftwareKeyboardController.current

    var address by remember { mutableStateOf("") }
    var findQuery by remember { mutableStateOf("") }
    var menuOpen by remember { mutableStateOf(false) }
    var emberDialog by remember { mutableStateOf(false) }
    var zoomDialog by remember { mutableStateOf(false) }
    var translateDialog by remember { mutableStateOf(false) }

    LaunchedEffect(tab?.url) {
        address = if (tab == null || tab.url == BrowserTab.HOME_URL) "" else tab.url
    }

    val canGoBack = tab?.webView?.canGoBack() == true

    BackHandler(enabled = fullscreen != null) { vm.exitFullscreen() }
    BackHandler(enabled = fullscreen == null && findOpen) { vm.closeFind() }
    BackHandler(enabled = fullscreen == null && !findOpen && canGoBack) {
        if (!vm.goBack()) vm.goHome()
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
    ) {
        if (update != null) {
            Surface(color = MaterialTheme.colorScheme.primary, modifier = Modifier.fillMaxWidth()) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier
                        .padding(horizontal = 12.dp, vertical = 6.dp)
                        .clickable { vm.dismissUpdate() }
                ) {
                    Text(
                        stringResource(R.string.update_available, update ?: ""),
                        color = MaterialTheme.colorScheme.onPrimary,
                        style = MaterialTheme.typography.labelMedium,
                        modifier = Modifier.weight(1f)
                    )
                    Icon(Icons.Filled.Close, null, tint = MaterialTheme.colorScheme.onPrimary, modifier = Modifier.size(16.dp))
                }
            }
        }

        TabStrip(vm, tabs, currentId)

        // Toolbar: back, forward, reload, home, address, fire meter, menu
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 2.dp, vertical = if (settings.compactUi) 0.dp else 4.dp)
        ) {
            IconButton(onClick = { if (!vm.goBack()) vm.goHome() }) {
                Icon(Icons.Filled.ArrowBack, stringResource(R.string.cd_back))
            }
            IconButton(onClick = { vm.goForward() }) {
                Icon(Icons.Filled.ArrowForward, stringResource(R.string.cd_forward))
            }
            IconButton(onClick = { vm.reload() }) {
                Icon(Icons.Filled.Refresh, stringResource(R.string.cd_reload))
            }
            IconButton(onClick = { vm.goHome() }) {
                Icon(Icons.Filled.Home, stringResource(R.string.cd_home))
            }
            OutlinedTextField(
                value = address,
                onValueChange = { address = it },
                placeholder = { Text(stringResource(R.string.home_search_hint), fontSize = 13.sp) },
                singleLine = true,
                shape = RoundedCornerShape(50),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                keyboardActions = KeyboardActions(
                    onGo = {
                        keyboard?.hide()
                        if (address.isNotBlank()) {
                            vm.navigate(address)
                        } else {
                            vm.goHome()
                        }
                    }
                ),
                trailingIcon = {
                    if (tab != null && tab.url != BrowserTab.HOME_URL && tab.url.startsWith("http")) {
                        IconButton(onClick = {
                            if (vm.isBookmarked(tab.url)) {
                                vm.removeBookmarkByUrl(tab.url)
                                Toast.makeText(context, R.string.toast_bookmark_removed, Toast.LENGTH_SHORT).show()
                            } else {
                                vm.addBookmark(tab.title, tab.url)
                                Toast.makeText(context, R.string.toast_bookmarked, Toast.LENGTH_SHORT).show()
                            }
                        }) {
                            Icon(
                                if (vm.isBookmarked(tab.url)) Icons.Filled.Star else Icons.Filled.StarBorder,
                                stringResource(R.string.toolbar_add_bookmark),
                                tint = MaterialTheme.colorScheme.primary
                            )
                        }
                    }
                },
                modifier = Modifier
                    .weight(1f)
                    .height(50.dp)
            )
            FireMeterChip(memory, settings.memoryLimitMb) {
                vm.sleepOthers()
                Toast.makeText(
                    context,
                    context.getString(R.string.toast_slept, vm.sleptCount()),
                    Toast.LENGTH_SHORT
                ).show()
            }
            Box {
                IconButton(onClick = { menuOpen = true }) {
                    Icon(Icons.Filled.MoreVert, stringResource(R.string.cd_menu))
                }
                DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_new_tab)) },
                        onClick = { menuOpen = false; vm.newHomeTab() }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_ember_tab)) },
                        onClick = { menuOpen = false; emberDialog = true }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_bookmarks)) },
                        onClick = { menuOpen = false; vm.open(Screen.BOOKMARKS) }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_history)) },
                        onClick = { menuOpen = false; vm.open(Screen.HISTORY) }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_downloads)) },
                        onClick = { menuOpen = false; vm.open(Screen.DOWNLOADS) }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_find)) },
                        onClick = { menuOpen = false; vm.openFind() }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_translate)) },
                        onClick = { menuOpen = false; translateDialog = true }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_zoom)) },
                        onClick = { menuOpen = false; zoomDialog = true }
                    )
                    DropdownMenuItem(
                        text = { Text(stringResource(R.string.toolbar_settings)) },
                        onClick = { menuOpen = false; vm.open(Screen.SETTINGS) }
                    )
                }
            }
        }

        progress?.let {
            LinearProgressIndicator(
                progress = { it },
                modifier = Modifier.fillMaxWidth()
            )
        }

        Box(
            modifier = Modifier
                .fillMaxSize()
                .weight(1f)
        ) {
            if (tab == null || tab.url == BrowserTab.HOME_URL) {
                HomePage(
                    settings = settings,
                    memory = memory,
                    onNavigate = { vm.navigate(it) },
                    onEmber = { emberDialog = true },
                    onCycleWallpaper = { vm.cycleWallpaper() }
                )
            } else {
                WebViewHost(tab, vm)
            }
            if (findOpen) {
                Surface(
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .padding(12.dp)
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        OutlinedTextField(
                            value = findQuery,
                            onValueChange = { findQuery = it },
                            placeholder = { Text(stringResource(R.string.find_hint), fontSize = 13.sp) },
                            singleLine = true,
                            modifier = Modifier
                                .weight(1f)
                                .padding(horizontal = 8.dp)
                        )
                        Text(
                            if (findCount > 0) findCount.toString() else "",
                            style = MaterialTheme.typography.labelMedium,
                            modifier = Modifier.padding(horizontal = 6.dp)
                        )
                        IconButton(onClick = { vm.findNext(false) }) {
                            Icon(Icons.Filled.KeyboardArrowUp, null)
                        }
                        IconButton(onClick = { vm.findNext(true) }) {
                            Icon(Icons.Filled.KeyboardArrowDown, null)
                        }
                        IconButton(onClick = { vm.closeFind(); findQuery = "" }) {
                            Icon(Icons.Filled.Close, null)
                        }
                    }
                }
            }
            fullscreen?.let { view ->
                Box(
                    Modifier
                        .fillMaxSize()
                        .background(Color.Black)
                ) {
                    AndroidView(factory = { view }, modifier = Modifier.fillMaxSize())
                }
            }
        }
    }

    if (emberDialog) {
        var minutes by remember { mutableStateOf(settings.emberMinutes.toFloat()) }
        AlertDialog(
            onDismissRequest = { emberDialog = false },
            title = { Text(stringResource(R.string.ember_dialog_title)) },
            text = {
                Column {
                    Text(
                        stringResource(R.string.ember_dialog_text),
                        style = MaterialTheme.typography.bodyMedium
                    )
                    Text(
                        stringResource(R.string.settings_min, minutes.toInt()),
                        fontWeight = FontWeight.Bold,
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.padding(top = 8.dp)
                    )
                    Slider(
                        value = minutes,
                        onValueChange = { minutes = it },
                        valueRange = 5f..60f
                    )
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    vm.addEmberTab(minutes.toInt())
                    emberDialog = false
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = {
                TextButton(onClick = { emberDialog = false }) { Text(stringResource(R.string.cancel)) }
            }
        )
    }

    if (zoomDialog && tab != null && tab.url.startsWith("http")) {
        val host = hostOf(tab.url) ?: ""
        var zoom by remember { mutableStateOf(vm.siteZoomOf(host).toFloat()) }
        AlertDialog(
            onDismissRequest = { zoomDialog = false },
            title = { Text(stringResource(R.string.zoom_dialog_title)) },
            text = {
                Column {
                    Text(
                        stringResource(R.string.zoom_current, host.ifEmpty { tab.url.take(30) }),
                        style = MaterialTheme.typography.bodyMedium
                    )
                    Text(
                        zoom.toInt().toString() + "%",
                        fontWeight = FontWeight.Bold,
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.padding(top = 8.dp)
                    )
                    Slider(
                        value = zoom,
                        onValueChange = { zoom = it },
                        valueRange = 50f..200f
                    )
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    vm.setSiteZoom(host, zoom.toInt())
                    zoomDialog = false
                }) { Text(stringResource(R.string.save)) }
            },
            dismissButton = {
                TextButton(onClick = { zoomDialog = false }) { Text(stringResource(R.string.cancel)) }
            }
        )
    }

    if (translateDialog) {
        AlertDialog(
            onDismissRequest = { translateDialog = false },
            title = { Text(stringResource(R.string.translate_dialog_title)) },
            text = {
                Column {
                    Text(
                        stringResource(R.string.translate_dialog_note),
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(bottom = 8.dp)
                    )
                    androidx.compose.foundation.lazy.LazyColumn(
                        modifier = Modifier.height(280.dp)
                    ) {
                        items(Injector.translateLanguages) { pair ->
                            Text(
                                pair.second,
                                style = MaterialTheme.typography.bodyLarge,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable {
                                        vm.translatePage(pair.first)
                                        translateDialog = false
                                    }
                                    .padding(vertical = 10.dp)
                            )
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { translateDialog = false }) { Text(stringResource(R.string.close)) }
            }
        )
    }
}

@Composable
fun WebViewHost(tab: BrowserTab, vm: MadifyViewModel) {
    AndroidView(
        modifier = Modifier.fillMaxSize(),
        factory = { ctx ->
            val wv = vm.ensureWebView(tab, ctx)
            (wv.parent as? ViewGroup)?.removeView(wv)
            if (tab.url != BrowserTab.HOME_URL && tab.url.isNotEmpty() && wv.url == null) {
                wv.loadUrl(tab.url)
            }
            if (tab.isAsleep) vm.wakeTab(tab.id)
            wv
        },
        update = { wv -> vm.syncWebViewSettings(wv) }
    )
}

@Composable
private fun TabStrip(
    vm: MadifyViewModel,
    tabs: List<BrowserTab>,
    currentId: java.util.UUID?
) {
    val current = currentId
    val tick by vm.tick.collectAsState()
    Row(verticalAlignment = Alignment.CenterVertically) {
        LazyRow(
            modifier = Modifier.weight(1f),
            contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 6.dp)
        ) {
            items(tabs, key = { it.id }) { t ->
                val selected = t.id == current
                Surface(
                    shape = RoundedCornerShape(topStart = 10.dp, topEnd = 10.dp),
                    color = if (selected) MaterialTheme.colorScheme.surfaceVariant
                    else MaterialTheme.colorScheme.background,
                    modifier = Modifier
                        .padding(horizontal = 2.dp, vertical = 4.dp)
                        .clickable { vm.switchTo(t.id) }
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier.padding(start = 10.dp)
                    ) {
                        if (t.isEmber) {
                            val left = ((t.emberDeadline - tick).coerceAtLeast(0)) / 1000
                            Icon(
                                Icons.Filled.LocalFireDepartment,
                                null,
                                tint = Color(0xFFFF9F2F),
                                modifier = Modifier.size(13.dp)
                            )
                            Text(
                                " " + String.format(
                                    "%02d:%02d",
                                    (left / 60).toInt(),
                                    (left % 60).toInt()
                                ),
                                fontSize = 11.sp,
                                color = Color(0xFFFF9F2F)
                            )
                        }
                        Text(
                            text = if (t.url == BrowserTab.HOME_URL) "Madify" else hostOf(t.url) ?: t.title,
                            fontSize = 12.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                            color = if (t.isAsleep) MaterialTheme.colorScheme.onSurfaceVariant
                            else MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier
                                .width(110.dp)
                                .padding(vertical = 9.dp, horizontal = 4.dp)
                        )
                        if (t.isAsleep) {
                            Text("z", fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        IconButton(onClick = { vm.closeTab(t.id) }, modifier = Modifier.size(26.dp)) {
                            Icon(Icons.Filled.Close, null, modifier = Modifier.size(14.dp))
                        }
                    }
                }
            }
        }
        IconButton(onClick = { vm.newHomeTab() }) {
            Icon(Icons.Filled.Add, stringResource(R.string.toolbar_new_tab))
        }
        IconButton(onClick = { vm.addEmberTab() }) {
            Icon(Icons.Filled.LocalFireDepartment, stringResource(R.string.toolbar_ember_tab), tint = Color(0xFFFF9F2F))
        }
        IconButton(onClick = { vm.open(Screen.TABS) }) {
            Icon(Icons.Filled.Tab, stringResource(R.string.cd_menu))
        }
    }
}

fun hostOf(url: String): String? = try {
    java.net.URI(url).host?.removePrefix("www.")
} catch (e: Exception) {
    null
}
