package local.markhor.mobile.design

import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color

/* same blue and orange as the web alternate */
enum class DiffColours(val label: String, val addArgb: Long?, val removeArgb: Long?) {
    Standard("Green and red", null, null),
    BlueOrange("Blue and orange", 0xFF4C8DFF, 0xFFF0A030),
}

val LocalDiffColours = staticCompositionLocalOf { DiffColours.Standard }

/* null argb keeps the theme colour */
fun diffAdd(mode: DiffColours, theme: Color): Color = mode.addArgb?.let { Color(it) } ?: theme

fun diffRemove(mode: DiffColours, theme: Color): Color = mode.removeArgb?.let { Color(it) } ?: theme
