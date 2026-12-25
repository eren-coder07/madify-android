package com.madify.android.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.LocalFireDepartment
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.madify.android.R
import com.madify.android.core.MemorySnapshot

fun wallpaperRes(id: String): Int? = when (id) {
    "crater" -> R.drawable.wallpaper_crater
    "ember" -> R.drawable.wallpaper_ember
    "aurora" -> R.drawable.wallpaper_aurora
    "batik" -> R.drawable.wallpaper_batik
    "moon" -> R.drawable.wallpaper_moon
    "smoke" -> R.drawable.wallpaper_smoke
    else -> null
}

fun formatBytes(bps: Long): String = when {
    bps >= 1_048_576 -> String.format("%.1f MB", bps / 1_048_576f)
    bps >= 1024 -> String.format("%.0f KB", bps / 1024f)
    else -> bps.toString() + " B"
}

/** The fire meter: live memory use in the toolbar, like the original. */
@Composable
fun FireMeterChip(memory: MemorySnapshot, limitMb: Int, onClick: () -> Unit) {
    val fraction = if (limitMb > 0) {
        memory.usedMb / limitMb.toFloat()
    } else {
        memory.usedMb / memory.totalMb.coerceAtLeast(1).toFloat()
    }
    val color = when {
        fraction < 0.5f -> Color(0xFF2FAF62)
        fraction < 0.8f -> Color(0xFFFF9F2F)
        else -> Color(0xFFE02A55)
    }
    Surface(
        shape = RoundedCornerShape(50),
        color = MaterialTheme.colorScheme.surfaceVariant,
        modifier = Modifier.clickable(onClick = onClick)
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)
        ) {
            Icon(
                Icons.Filled.LocalFireDepartment,
                contentDescription = null,
                tint = color,
                modifier = Modifier.size(16.dp)
            )
            Text(
                text = memory.usedMb.toString() + " MB",
                style = MaterialTheme.typography.labelMedium,
                color = color,
                modifier = Modifier.padding(start = 4.dp)
            )
        }
    }
}

/** Letter tile used when there is no favicon. */
@Composable
fun LetterTile(title: String, size: Dp) {
    val letter = title.trim().take(1).uppercase().ifEmpty { "M" }
    val hue = (letter.first().code * 37 % 360).toFloat()
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier
            .size(size)
            .background(Color.hsv(hue, 0.45f, 0.55f), shape = CircleShape)
    ) {
        Text(
            text = letter,
            color = Color.White,
            fontWeight = FontWeight.Bold,
            fontSize = 14.sp,
            textAlign = TextAlign.Center
        )
    }
}

@Composable
fun ShortcutTile(label: String, url: String, onClick: (String) -> Unit) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Surface(
            shape = RoundedCornerShape(16.dp),
            color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
            modifier = Modifier
                .size(56.dp)
                .clickable { onClick(url) }
        ) {
            Box(contentAlignment = Alignment.Center) {
                Text(
                    text = label.take(1),
                    fontSize = 22.sp,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.primary
                )
            }
        }
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = Color.White,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(top = 6.dp)
        )
    }
}

/** Static wallpaper layer. The Living Crater canvas is drawn by the caller. */
@Composable
fun WallpaperImage(id: String, customPath: String, modifier: Modifier) {
    if (id == "custom" && customPath.isNotEmpty()) {
        val bmp = remember(customPath) { decodeScaled(customPath) }
        if (bmp != null) {
            Image(
                bitmap = bmp.asImageBitmap(),
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = modifier
            )
        }
    } else if (id != "crater") {
        val res = wallpaperRes(id) ?: R.drawable.wallpaper_crater
        Image(
            painter = painterResource(res),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = modifier
        )
    }
}

private fun decodeScaled(path: String): android.graphics.Bitmap? = try {
    val opts = android.graphics.BitmapFactory.Options().apply { inJustDecodeBounds = true }
    android.graphics.BitmapFactory.decodeFile(path, opts)
    val sample = maxOf(1, minOf(opts.outWidth, opts.outHeight) / 1280)
    android.graphics.BitmapFactory.Options().apply { inSampleSize = sample }
        .let { android.graphics.BitmapFactory.decodeFile(path, it) }
} catch (e: Exception) {
    null
}
