package com.madify.android.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.LocalFireDepartment
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Wallpaper
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.madify.android.R
import com.madify.android.core.MemorySnapshot
import com.madify.android.core.MadifySettings
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter
import kotlin.math.sin

/**
 * The Living Crater: a volcano on the home page. Its lava grows as memory use
 * rises, and its sky follows the time of day - like the original Madify.
 */
@Composable
fun LivingCrater(usedFraction: Float, modifier: Modifier) {
    val now = remember { LocalDateTime.now() }
    val hour = now.hour + now.minute / 60f
    val sky = skyPalette(hour)
    val nightness = nightAmount(hour)

    val stars = remember {
        List(90) {
            Triple(
                androidx.compose.ui.geometry.Offset(
                    (0..1000).random() / 1000f,
                    (0..600).random() / 1000f
                ),
                (1..3).random() / 2.5f,
                (0.15f + (0..70).random() / 100f)
            )
        }
    }
    val transition = rememberInfiniteTransition(label = "crater")
    val phase by transition.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(6000, easing = LinearEasing), RepeatMode.Restart),
        label = "phase"
    )
    val intensity = (0.25f + usedFraction * 0.75f).coerceIn(0.15f, 1f)

    Canvas(modifier) {
        val w = size.width
        val h = size.height
        // sky
        drawRect(
            brush = Brush.verticalGradient(
                colors = sky,
                startY = 0f,
                endY = h * 0.82f
            )
        )
        // stars
        if (nightness > 0.05f) {
            for (s in stars) {
                drawCircle(
                    color = Color.White.copy(alpha = s.third * nightness),
                    radius = s.second,
                    center = Offset(s.first.x * w, s.first.y * h)
                )
            }
        }
        // moon
        drawCircle(
            color = Color(0xFFEDEAE0).copy(alpha = 0.9f * nightness.coerceAtLeast(0.3f)),
            radius = w * 0.045f,
            center = Offset(w * 0.18f, h * 0.12f)
        )
        // distant ridge
        val ridge = Path().apply {
            moveTo(0f, h * 0.80f)
            var x = 0f
            while (x < w * 0.62f) {
                lineTo(x, h * (0.76f + 0.035f * sin(x / 90f)))
                x += 26f
            }
            lineTo(w * 0.62f, h * 0.86f)
            lineTo(0f, h)
            close()
        }
        drawPath(ridge, color = Color(0xFF28122C))
        // volcano
        val cone = Path().apply {
            moveTo(w * 0.34f, h)
            lineTo(w * 0.56f, h * 0.72f)
            lineTo(w * 0.665f, h * 0.44f)
            lineTo(w * 0.70f, h * 0.435f)
            lineTo(w * 0.755f, h * 0.46f)
            lineTo(w * 0.86f, h * 0.76f)
            lineTo(w * 1.02f, h)
            close()
        }
        drawPath(cone, color = Color(0xFF140B12))
        // crater glow, grows with memory use
        val crater = Offset(w * 0.6825f, h * 0.452f)
        drawCircle(Color(0xFFFF7A2F).copy(alpha = 0.25f * intensity), w * 0.10f * (0.7f + intensity), crater)
        drawCircle(Color(0xFFFF8C28).copy(alpha = 0.45f * intensity), w * 0.06f * (0.7f + intensity), crater)
        drawCircle(Color(0xFFFFC14D).copy(alpha = 0.85f * intensity), w * 0.028f * (0.7f + intensity), crater)
        // lava lake in the crater, rises with memory use
        drawCircle(Color(0xFFFFD14D), w * (0.012f + 0.022f * usedFraction), crater)
        // lava streaks down the slope
        val streaks = listOf(
            listOf(0.683f to 0.45f, 0.675f to 0.50f, 0.687f to 0.55f, 0.672f to 0.62f, 0.680f to 0.70f, 0.670f to 0.78f),
            listOf(0.715f to 0.47f, 0.730f to 0.53f, 0.712f to 0.59f, 0.728f to 0.66f, 0.715f to 0.73f, 0.730f to 0.82f)
        )
        streaks.forEach { s ->
            val path = Path().apply {
                s.forEachIndexed { i, (fx, fy) ->
                    if (i == 0) moveTo(w * fx, h * fy) else lineTo(w * fx, h * fy)
                }
            }
            drawPath(path, Color(0xFFFF6E1E).copy(alpha = 0.55f * intensity), style = Stroke(width = w * 0.010f))
            drawPath(path, Color(0xFFFFC14D).copy(alpha = 0.8f * intensity), style = Stroke(width = w * 0.004f))
        }
        // smoke plume
        for (i in 0..3) {
            val p = (phase + i / 4f) % 1f
            val cx = w * (0.70f + 0.05f * p)
            val cy = h * 0.44f - p * h * 0.20f - i * h * 0.012f
            drawCircle(
                Color(0xFF8C6E64).copy(alpha = (0.35f * (1f - p)).coerceAtMost(0.35f)),
                w * (0.045f + 0.05f * p),
                Offset(cx, cy)
            )
        }
        // rising embers
        for (i in 0..11) {
            val p = (phase * 1.6f + i / 12f) % 1f
            val cx = w * (0.68f + 0.035f * sin(p * 9f + i))
            val cy = h * 0.46f - p * h * 0.16f
            drawCircle(
                Color(0xFFFFA030).copy(alpha = (1f - p) * 0.9f),
                w * 0.004f,
                Offset(cx, cy)
            )
        }
        // foreground ground
        val ground = Path().apply {
            moveTo(0f, h)
            lineTo(0f, h * 0.92f)
            lineTo(w * 0.30f, h * 0.88f)
            lineTo(w * 0.62f, h * 0.90f)
            lineTo(w, h * 0.88f)
            lineTo(w, h)
            close()
        }
        drawPath(ground, color = Color(0xFF0C070E))
    }
}

/** Four sky palettes blend by hour: night, dawn, day, dusk, back to night. */
private fun skyPalette(hour: Float): List<Color> {
    val night = listOf(Color(0xFF0A0714), Color(0xFF1E1030), Color(0xFF3A1C4E))
    val dawn = listOf(Color(0xFF2A1A3E), Color(0xFF7A3A6A), Color(0xFFD97A50))
    val day = listOf(Color(0xFF4A6AB0), Color(0xFF8A9AD8), Color(0xFFD8B0A0))
    val dusk = listOf(Color(0xFF1E1030), Color(0xFF7A2860), Color(0xFFE07040))
    val keys = listOf(
        0f to night, 5.5f to night, 7f to dawn, 12f to day,
        17f to day, 19f to dusk, 21.5f to night, 24f to night
    )
    var c0 = keys.first()
    var c1 = keys.last()
    for (i in 0 until keys.size - 1) {
        if (hour >= keys[i].first && hour <= keys[i + 1].first) {
            c0 = keys[i]
            c1 = keys[i + 1]
            break
        }
    }
    val t = ((hour - c0.first) / (c1.first - c0.first).coerceAtLeast(0.01f)).coerceIn(0f, 1f)
    return (0 until 3).map { i ->
        Color(
            lerpCh(c0.second[i].red, c1.second[i].red, t),
            lerpCh(c0.second[i].green, c1.second[i].green, t),
            lerpCh(c0.second[i].blue, c1.second[i].blue, t)
        )
    }
}

private fun lerpCh(a: Float, b: Float, t: Float) = a + (b - a) * t

private fun nightAmount(hour: Float): Float = when {
    hour < 5f || hour >= 21.5f -> 1f
    hour < 7.5f -> 1f - (hour - 5f) / 2.5f
    hour < 18.5f -> 0f
    else -> (hour - 18.5f) / 3f
}

/** The Madify home page: clock, greeting, search, shortcuts, and bottom buttons. */
@Composable
fun HomePage(
    settings: MadifySettings,
    memory: MemorySnapshot,
    onNavigate: (String) -> Unit,
    onEmber: () -> Unit,
    onCycleWallpaper: () -> Unit
) {
    var query by remember { mutableStateOf("") }
    var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
    val keyboard = LocalSoftwareKeyboardController.current

    LaunchedEffect(Unit) {
        while (true) {
            kotlinx.coroutines.delay(1000)
            now = System.currentTimeMillis()
        }
    }

    val fraction = if (memory.totalMb > 0) {
        (memory.usedMb.toFloat() / memory.totalMb).coerceIn(0f, 1f)
    } else 0.2f

    Box(modifier = Modifier.fillMaxSize()) {
        LivingCrater(fraction, Modifier.fillMaxSize())
        WallpaperImage(
            settings.wallpaperId,
            settings.wallpaperCustomPath,
            Modifier.fillMaxSize()
        )
        Box(
            Modifier
                .fillMaxSize()
                .background(
                    Brush.verticalGradient(
                        listOf(Color(0x40000000), Color(0x14000000), Color(0x59000000))
                    )
                )
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .systemBarsPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 24.dp),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            Spacer(Modifier.height(72.dp))
            if (settings.showClock) {
                val ldt = remember(now) { LocalDateTime.now() }
                val pattern = if (settings.use24hClock) "HH:mm" else "h:mm a"
                Text(
                    text = ldt.format(DateTimeFormatter.ofPattern(pattern)),
                    color = Color.White,
                    fontSize = 56.sp,
                    fontWeight = FontWeight.Light,
                    textAlign = TextAlign.Center
                )
            }
            if (settings.showGreeting) {
                val ldt = remember(now) { LocalDateTime.now() }
                val greeting = when (ldt.hour) {
                    in 5..11 -> stringResource(R.string.greeting_morning)
                    in 12..17 -> stringResource(R.string.greeting_afternoon)
                    in 18..22 -> stringResource(R.string.greeting_evening)
                    else -> stringResource(R.string.greeting_night)
                }
                Text(
                    text = greeting + "  -  " +
                        ldt.format(DateTimeFormatter.ofPattern("EEEE, MMMM d")),
                    color = Color(0xFFE8DCD6),
                    fontSize = 14.sp,
                    modifier = Modifier.padding(top = 8.dp)
                )
            }
            Spacer(Modifier.height(28.dp))
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                placeholder = { Text(stringResource(R.string.home_search_hint)) },
                leadingIcon = {
                    Icon(Icons.Filled.LocalFireDepartment, null, tint = Color(0xFFFF7A2F))
                },
                trailingIcon = {
                    Icon(Icons.Filled.Search, null, tint = Color(0xFFB9A99C))
                },
                singleLine = true,
                shape = RoundedCornerShape(50),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(
                    onSearch = {
                        keyboard?.hide()
                        if (query.isNotBlank()) onNavigate(query)
                    }
                ),
                colors = OutlinedTextFieldDefaults.colors(
                    focusedContainerColor = Color(0xF1251C16),
                    unfocusedContainerColor = Color(0xE6251C16),
                    focusedBorderColor = Color(0xFFFF7A2F),
                    unfocusedBorderColor = Color(0x66FF7A2F),
                    focusedTextColor = Color.White,
                    unfocusedTextColor = Color.White,
                    cursorColor = Color(0xFFFF7A2F)
                ),
                modifier = Modifier
                    .fillMaxWidth()
                    .height(56.dp)
            )
            if (settings.showShortcuts) {
                Spacer(Modifier.height(28.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(28.dp)) {
                    ShortcutTile("Google", "https://www.google.com", onNavigate)
                    ShortcutTile("YouTube", "https://www.youtube.com", onNavigate)
                    ShortcutTile("Gmail", "https://mail.google.com", onNavigate)
                }
            }
            Spacer(Modifier.height(32.dp))
        }
        if (settings.showBottomButtons) {
            Row(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
                    .systemBarsPadding()
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Surface(
                    shape = RoundedCornerShape(50),
                    color = Color(0xB317110D),
                    modifier = Modifier.clickable { onEmber() }
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp)
                    ) {
                        Icon(
                            Icons.Filled.LocalFireDepartment,
                            null,
                            tint = Color(0xFFFF9F2F),
                            modifier = Modifier.size(16.dp)
                        )
                        Text(
                            stringResource(R.string.home_ember_tab),
                            color = Color.White,
                            fontSize = 13.sp,
                            modifier = Modifier.padding(start = 6.dp)
                        )
                    }
                }
                Surface(
                    shape = RoundedCornerShape(50),
                    color = Color(0xB317110D),
                    modifier = Modifier.clickable { onCycleWallpaper() }
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp)
                    ) {
                        Icon(
                            Icons.Filled.Wallpaper,
                            null,
                            tint = Color(0xFFE8DCD6),
                            modifier = Modifier.size(16.dp)
                        )
                        Text(
                            stringResource(R.string.home_wallpaper),
                            color = Color.White,
                            fontSize = 13.sp,
                            modifier = Modifier.padding(start = 6.dp)
                        )
                    }
                }
            }
        }
    }
}
