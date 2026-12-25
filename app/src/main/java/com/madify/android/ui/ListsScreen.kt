package com.madify.android.ui

import android.content.Intent
import android.widget.Toast
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.OpenInNew
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.madify.android.R
import com.madify.android.core.DownloadState
import com.madify.android.core.MadifyViewModel
import com.madify.android.core.Screen
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Bookmarks, history, and downloads. */
@Composable
fun ListsScreen(vm: MadifyViewModel, mode: Screen) {
    val context = LocalContext.current

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .systemBarsPadding()
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp, vertical = 6.dp)
        ) {
            IconButton(onClick = { vm.open(Screen.BROWSER) }) {
                Icon(Icons.Filled.Close, stringResource(R.string.close))
            }
            Text(
                text = when (mode) {
                    Screen.BOOKMARKS -> stringResource(R.string.toolbar_bookmarks)
                    Screen.HISTORY -> stringResource(R.string.toolbar_history)
                    else -> stringResource(R.string.toolbar_downloads)
                },
                style = MaterialTheme.typography.titleLarge,
                modifier = Modifier.weight(1f)
            )
            if (mode == Screen.HISTORY) {
                TextButton(onClick = { vm.clearHistory() }) {
                    Text(stringResource(R.string.settings_clear_history))
                }
            }
        }
        when (mode) {
            Screen.BOOKMARKS -> BookmarksList(vm)
            Screen.HISTORY -> HistoryList(vm)
            else -> DownloadsList(vm, context)
        }
    }
}

@Composable
private fun BookmarksList(vm: MadifyViewModel) {
    val bookmarks by vm.bookmarks.collectAsState()
    if (bookmarks.isEmpty()) {
        EmptyView(stringResource(R.string.lists_empty_bookmarks))
        return
    }
    LazyColumn(contentPadding = androidx.compose.foundation.layout.PaddingValues(12.dp)) {
        items(bookmarks, key = { it.id }) { b ->
            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { vm.navigate(b.url) }
                    .padding(vertical = 8.dp)
            ) {
                LetterTile(b.title, 36.dp)
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .padding(horizontal = 10.dp)
                ) {
                    Text(
                        b.title,
                        style = MaterialTheme.typography.bodyMedium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                    Text(
                        b.url,
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
                IconButton(onClick = { vm.removeBookmark(b.id) }) {
                    Icon(Icons.Filled.Delete, stringResource(R.string.delete))
                }
            }
        }
    }
}

@Composable
private fun HistoryList(vm: MadifyViewModel) {
    val history by vm.history.collectAsState()
    var query by remember { mutableStateOf("") }
    Column {
        OutlinedTextField(
            value = query,
            onValueChange = { query = it },
            singleLine = true,
            shape = androidx.compose.foundation.shape.RoundedCornerShape(50),
            placeholder = { Text(stringResource(R.string.find_hint)) },
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp)
        )
        val filtered = history.filter {
            query.isBlank() || it.title.contains(query, true) || it.url.contains(query, true)
        }
        if (filtered.isEmpty()) {
            EmptyView(stringResource(R.string.lists_empty_history))
            return
        }
        val fmt = remember { SimpleDateFormat("EEE, d MMM", Locale.getDefault()) }
        LazyColumn(contentPadding = androidx.compose.foundation.layout.PaddingValues(12.dp)) {
            items(filtered, key = { it.id }) { h ->
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { vm.navigate(h.url) }
                        .padding(vertical = 8.dp)
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            h.title,
                            style = MaterialTheme.typography.bodyMedium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        Text(
                            fmt.format(Date(h.visitedAt)) + "  -  " + (hostOf(h.url) ?: h.url),
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun DownloadsList(vm: MadifyViewModel, context: android.content.Context) {
    val items by vm.downloader.items.collectAsState()
    if (items.isEmpty()) {
        EmptyView(stringResource(R.string.lists_empty_downloads))
        return
    }
    LazyColumn(contentPadding = androidx.compose.foundation.layout.PaddingValues(12.dp)) {
        items(items, key = { it.id }) { d ->
            Surface(
                shape = androidx.compose.foundation.shape.RoundedCornerShape(12.dp),
                color = MaterialTheme.colorScheme.surfaceVariant,
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 6.dp)
            ) {
                Column(Modifier.padding(12.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            d.fileName,
                            style = MaterialTheme.typography.bodyMedium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f)
                        )
                        Text(
                            when (d.state) {
                                DownloadState.RUNNING -> formatBytes(d.speedBps) + "/s"
                                DownloadState.PAUSED -> stringResource(R.string.downloads_paused)
                                DownloadState.DONE -> stringResource(R.string.downloads_done)
                                DownloadState.FAILED -> stringResource(R.string.downloads_failed)
                                else -> ""
                            },
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    if (d.state == DownloadState.RUNNING || d.state == DownloadState.PAUSED) {
                        if (d.total > 0) {
                            LinearProgressIndicator(
                                progress = {
                                    (d.downloaded.toDouble() / d.total).toFloat().coerceIn(0f, 1f)
                                },
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(vertical = 8.dp)
                            )
                        } else {
                            LinearProgressIndicator(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(vertical = 8.dp)
                            )
                        }
                        Text(
                            formatBytes(d.downloaded) +
                                if (d.total > 0) " / " + formatBytes(d.total) else "",
                            fontSize = 11.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    Row(modifier = Modifier.align(Alignment.End)) {
                        if (d.state == DownloadState.RUNNING) {
                            IconButton(onClick = { vm.downloader.pause(d.id) }) {
                                Icon(Icons.Filled.Pause, null)
                            }
                        }
                        if (d.state == DownloadState.PAUSED) {
                            IconButton(onClick = { vm.downloader.resume(d.id) }) {
                                Icon(Icons.Filled.PlayArrow, null)
                            }
                        }
                        if (d.state == DownloadState.DONE && d.savedUri != null) {
                            IconButton(onClick = {
                                try {
                                    val i = Intent(Intent.ACTION_VIEW, android.net.Uri.parse(d.savedUri))
                                        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                                    context.startActivity(i)
                                } catch (e: Exception) {
                                    Toast.makeText(context, d.savedUri, Toast.LENGTH_SHORT).show()
                                }
                            }) {
                                Icon(Icons.Filled.OpenInNew, stringResource(R.string.downloads_open))
                            }
                        }
                        IconButton(onClick = { vm.downloader.remove(d.id) }) {
                            Icon(Icons.Filled.Delete, stringResource(R.string.downloads_delete))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun EmptyView(text: String) {
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier
            .fillMaxSize()
            .padding(24.dp)
    ) {
        Text(text, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}
