package com.madify.android.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.DarkMode
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.LocalFireDepartment
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.madify.android.R
import com.madify.android.browser.BrowserTab
import com.madify.android.core.MadifyViewModel

/** The tab overview: every tab, its favicon, and its state. */
@Composable
fun TabSwitcher(vm: MadifyViewModel) {
    val tabs by vm.tabs.collectAsState()
    val currentId by vm.currentId.collectAsState()
    val tick by vm.tick.collectAsState()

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
                .padding(horizontal = 12.dp, vertical = 8.dp)
        ) {
            Text(
                stringResource(R.string.tabs_title),
                style = MaterialTheme.typography.titleLarge,
                modifier = Modifier.weight(1f)
            )
            IconButton(onClick = {
                for (t in tabs.toList()) vm.closeTab(t.id)
            }) {
                Icon(Icons.Filled.Delete, stringResource(R.string.menu_close_all))
            }
            IconButton(onClick = { vm.addEmberTab() }) {
                Icon(
                    Icons.Filled.LocalFireDepartment,
                    stringResource(R.string.toolbar_ember_tab),
                    tint = Color(0xFFFF9F2F)
                )
            }
            IconButton(onClick = { vm.newHomeTab() }) {
                Icon(Icons.Filled.Add, stringResource(R.string.tabs_new))
            }
        }
        LazyVerticalGrid(
            columns = GridCells.Adaptive(minSize = 150.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            contentPadding = androidx.compose.foundation.layout.PaddingValues(12.dp),
            modifier = Modifier.fillMaxSize()
        ) {
            items(tabs, key = { it.id }) { t ->
                val selected = t.id == currentId
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = if (t.isAsleep) MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f)
                    else MaterialTheme.colorScheme.surfaceVariant,
                    modifier = Modifier
                        .aspectRatio(0.85f)
                        .clickable { vm.switchTo(t.id) }
                        .then(
                            if (selected) Modifier.border(
                                2.dp,
                                MaterialTheme.colorScheme.primary,
                                RoundedCornerShape(14.dp)
                            ) else Modifier
                        )
                ) {
                    Column(modifier = Modifier.padding(10.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            LetterTile(t.title, 24.dp)
                            Box(Modifier.weight(1f))
                            if (t.isAsleep) {
                                Icon(
                                    Icons.Filled.DarkMode,
                                    null,
                                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.size(14.dp)
                                )
                            }
                            IconButton(onClick = { vm.closeTab(t.id) }, modifier = Modifier.size(28.dp)) {
                                Icon(Icons.Filled.Close, null, modifier = Modifier.size(15.dp))
                            }
                        }
                        Text(
                            text = if (t.url == BrowserTab.HOME_URL) "Madify" else t.title,
                            style = MaterialTheme.typography.bodyMedium,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.padding(top = 8.dp)
                        )
                        Text(
                            text = if (t.url == BrowserTab.HOME_URL) "about:home"
                            else (hostOf(t.url) ?: t.url).take(34),
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.padding(top = 2.dp)
                        )
                        Box(Modifier.weight(1f))
                        if (t.isEmber) {
                            val left = ((t.emberDeadline - tick).coerceAtLeast(0)) / 1000
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Icon(
                                    Icons.Filled.LocalFireDepartment,
                                    null,
                                    tint = Color(0xFFFF9F2F),
                                    modifier = Modifier.size(13.dp)
                                )
                                Text(
                                    String.format(
                                        "%02d:%02d",
                                        (left / 60).toInt(),
                                        (left % 60).toInt()
                                    ),
                                    fontSize = 11.sp,
                                    color = Color(0xFFFF9F2F)
                                )
                            }
                        }
                        if (t.blockedCount.get() > 0) {
                            Text(
                                text = stringResource(R.string.cr_blocked, t.blockedCount.get()),
                                fontSize = 10.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(top = 2.dp)
                            )
                        }
                    }
                }
            }
        }
    }
}
