package com.madify.android.core

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.ui.graphics.Color

/**
 * The 12 Madify themes, named after the original Windows browser:
 * Fire, Purple, Ocean, Forest, Gold, Rose, Ice, Neon, Sunset, Matcha, Coffee, Graphite.
 */
data class MadifyTheme(
    val id: String,
    val name: String,
    val accent: Color,
    val accentSoft: Color,
    val background: Color,
    val surface: Color,
    val surfaceAlt: Color,
    val text: Color,
    val textDim: Color
)

object Themes {
    private val textWarm = Color(0xFFF2EDE9)
    private val dimWarm = Color(0xFFA8A29E)

    val list = listOf(
        MadifyTheme("fire", "Fire", Color(0xFFFF6A2A), Color(0xFFE02A55),
            Color(0xFF17120E), Color(0xFF231C16), Color(0xFF2E261E), textWarm, dimWarm),
        MadifyTheme("purple", "Purple", Color(0xFF9A6AFF), Color(0xFF7A4AE0),
            Color(0xFF121016), Color(0xFF1C1822), Color(0xFF262230), textWarm, dimWarm),
        MadifyTheme("ocean", "Ocean", Color(0xFF2FA8FF), Color(0xFF1F7AE0),
            Color(0xFF0E1418), Color(0xFF16222B), Color(0xFF1E2E38), textWarm, dimWarm),
        MadifyTheme("forest", "Forest", Color(0xFF4CAF50), Color(0xFF2E7D32),
            Color(0xFF0F1610), Color(0xFF17221A), Color(0xFF1F2E24), textWarm, dimWarm),
        MadifyTheme("gold", "Gold", Color(0xFFE0A62F), Color(0xFFC08820),
            Color(0xFF16130C), Color(0xFF232016), Color(0xFF2E2A1E), textWarm, dimWarm),
        MadifyTheme("rose", "Rose", Color(0xFFE05A7A), Color(0xFFC03A5A),
            Color(0xFF171012), Color(0xFF231A1E), Color(0xFF2E2428), textWarm, dimWarm),
        MadifyTheme("ice", "Ice", Color(0xFF57C7E8), Color(0xFF2FA8D0),
            Color(0xFF0E1416), Color(0xFF162024), Color(0xFF1E2A30), textWarm, dimWarm),
        MadifyTheme("neon", "Neon", Color(0xFFC84AFF), Color(0xFFE05AFF),
            Color(0xFF12101A), Color(0xFF1C1828), Color(0xFF262232), textWarm, dimWarm),
        MadifyTheme("sunset", "Sunset", Color(0xFFFF7A59), Color(0xFFE04A6A),
            Color(0xFF16110F), Color(0xFF231B18), Color(0xFF2E2522), textWarm, dimWarm),
        MadifyTheme("matcha", "Matcha", Color(0xFF8BC34A), Color(0xFF689F38),
            Color(0xFF121609), Color(0xFF1B2214), Color(0xFF242E1C), textWarm, dimWarm),
        MadifyTheme("coffee", "Coffee", Color(0xFFB07B4F), Color(0xFF8A5E38),
            Color(0xFF14100C), Color(0xFF1F1913), Color(0xFF2A221A), textWarm, dimWarm),
        MadifyTheme("graphite", "Graphite", Color(0xFF9AA0A6), Color(0xFF6E7378),
            Color(0xFF121314), Color(0xFF1B1C1E), Color(0xFF242628), textWarm, dimWarm)
    )

    fun byId(id: String): MadifyTheme = list.firstOrNull { it.id == id } ?: list.first()

    private val lightBg = Color(0xFFF7F3EF)
    private val lightSurf = Color(0xFFFFFFFF)
    private val lightAlt = Color(0xFFEFE9E4)
    private val lightText = Color(0xFF201812)
    private val lightDim = Color(0xFF6E655E)
    private val amoledSurf = Color(0xFF0D0D0D)
    private val amoledAlt = Color(0xFF161616)

    /** Dark mode, soft light mode, and AMOLED black - like the original. */
    fun colorScheme(t: MadifyTheme, mode: String): ColorScheme {
        return when (mode) {
            "light" -> lightColorScheme(
                primary = t.accent, secondary = t.accentSoft,
                background = lightBg, surface = lightSurf, surfaceVariant = lightAlt,
                onBackground = lightText, onSurface = lightText, onSurfaceVariant = lightDim,
                outline = lightDim
            )
            "amoled" -> darkColorScheme(
                primary = t.accent, secondary = t.accentSoft,
                background = Color.Black, surface = amoledSurf, surfaceVariant = amoledAlt,
                onBackground = t.text, onSurface = t.text, onSurfaceVariant = t.textDim,
                outline = t.textDim
            )
            else -> darkColorScheme(
                primary = t.accent, secondary = t.accentSoft,
                background = t.background, surface = t.surface, surfaceVariant = t.surfaceAlt,
                onBackground = t.text, onSurface = t.text, onSurfaceVariant = t.textDim,
                outline = t.textDim
            )
        }
    }
}

/** The 6 built-in wallpapers of Madify, plus a custom image. */
object Wallpapers {
    val ids = listOf("crater", "ember", "aurora", "batik", "moon", "smoke", "custom")

    fun name(id: String): String = when (id) {
        "crater" -> "Crater"
        "ember" -> "Ember"
        "aurora" -> "Aurora"
        "batik" -> "Batik"
        "moon" -> "Moon"
        "smoke" -> "Smoke"
        else -> "Custom"
    }
}
