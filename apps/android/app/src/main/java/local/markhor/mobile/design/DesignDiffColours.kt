package local.markhor.mobile.design

import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import kotlin.math.pow
import kotlin.math.roundToInt

/* dark values match the web alternate */
enum class DiffColours(
    val label: String,
    val addArgb: Long?,
    val removeArgb: Long?,
    val addLightArgb: Long?,
    val removeLightArgb: Long?,
) {
    Standard("Green and red", null, null, null, null),
    BlueOrange("Blue and orange", 0xFF4C8DFF, 0xFFF0A030, 0xFF0A3F94, 0xFF6B3500),
}

val LocalDiffColours = staticCompositionLocalOf { DiffColours.Standard }

/* null argb keeps the theme colour */
fun diffAdd(mode: DiffColours, colors: DesignColors): Color =
    (if (colors.light) mode.addLightArgb else mode.addArgb)?.let { Color(it) } ?: colors.done

fun diffRemove(mode: DiffColours, colors: DesignColors): Color =
    (if (colors.light) mode.removeLightArgb else mode.removeArgb)?.let { Color(it) } ?: colors.failed

private fun channel(value: Int): Double =
    (value / 255.0).let { if (it <= 0.03928) it / 12.92 else ((it + 0.055) / 1.055).pow(2.4) }

private fun luminance(rgb: Long): Double =
    0.2126 * channel((rgb shr 16 and 0xFF).toInt()) + 0.7152 * channel((rgb shr 8 and 0xFF).toInt()) +
        0.0722 * channel((rgb and 0xFF).toInt())

private fun blend(fg: Long, bg: Long, alpha: Double): Long =
    listOf(16, 8, 0).fold(0L) { acc, shift ->
        val mixed = ((fg shr shift and 0xFF) * alpha + (bg shr shift and 0xFF) * (1 - alpha)).roundToInt()

        acc or (mixed.toLong() shl shift)
    }

/* text colour over its own 12% tint on ground */
fun tintContrast(text: Long, ground: Long): Double {
    val bright = luminance(text)
    val tinted = luminance(blend(text, ground, 0.12))

    return (maxOf(bright, tinted) + 0.05) / (minOf(bright, tinted) + 0.05)
}
