package local.markhor.mobile.design

import androidx.compose.ui.graphics.Color

private fun solid(rgb: Long): Color = Color(rgb or 0xFF000000)

class DesignColors(palette: R4Palette) {
    val ground = solid(palette.ground)
    val panel = solid(palette.panel)
    val card = solid(palette.card)
    val raised = solid(palette.raised)
    val line = solid(palette.line)
    val strongLine = solid(palette.strongLine)
    val text = solid(palette.text)
    val muted = solid(palette.muted)
    val faint = solid(palette.faint)
    val accent = solid(palette.accent)
    val working = solid(palette.working)
    val needsYou = solid(palette.needsYou)
    val done = solid(palette.done)
    val failed = solid(palette.failed)
    val light = isLight(palette)
}

/* the usage island is black in every theme */
val IslandBlack = Color(0xFF000000)
val IslandText = Color(0xFFE7E8EA)
val IslandMuted = Color(0xFF9CA0A8)
