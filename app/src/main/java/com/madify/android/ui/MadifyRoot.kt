package com.madify.android.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import com.madify.android.core.MadifySettings
import com.madify.android.core.MadifyViewModel
import com.madify.android.core.Screen
import com.madify.android.core.Themes

@Composable
fun MadifyRoot(vm: MadifyViewModel) {
    val settings by vm.settings.collectAsState()
    val screen by vm.screen.collectAsState()
    val theme = Themes.byId(settings.themeId)
    val scheme = remember(settings.themeId, settings.themeMode) {
        Themes.colorScheme(theme, settings.themeMode)
    }
    val density = LocalDensity.current

    MaterialTheme(colorScheme = scheme, typography = Typography()) {
        CompositionLocalProvider(
            LocalDensity provides Density(
                density.density,
                density.fontScale * settings.interfaceScale
            )
        ) {
            BackHandler(enabled = screen != Screen.BROWSER) { vm.open(Screen.BROWSER) }
            Surface(
                modifier = Modifier.fillMaxSize(),
                color = MaterialTheme.colorScheme.background
            ) {
                when (screen) {
                    Screen.BROWSER -> BrowserScreen(vm)
                    Screen.TABS -> TabSwitcher(vm)
                    Screen.SETTINGS -> SettingsScreen(vm)
                    Screen.BOOKMARKS -> ListsScreen(vm, Screen.BOOKMARKS)
                    Screen.HISTORY -> ListsScreen(vm, Screen.HISTORY)
                    Screen.DOWNLOADS -> ListsScreen(vm, Screen.DOWNLOADS)
                }
            }
        }
    }
}
