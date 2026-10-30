package local.markhor.mobile.chat

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import androidx.compose.ui.Modifier

/* how full the context window is */
@Composable
fun ChatContextRing(percent: Int) {
    val colors = Design.colors
    val tone = if (percent >= 90) colors.needsYou else colors.muted

    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        Canvas(Modifier.size(14.dp)) {
            val stroke = Stroke(width = 2.dp.toPx())
            val inset = stroke.width / 2
            val box = Size(size.width - stroke.width, size.height - stroke.width)

            drawArc(colors.line, 0f, 360f, false, Offset(inset, inset), box, style = stroke)
            drawArc(tone, -90f, 360f * percent.coerceIn(0, 100) / 100f, false, Offset(inset, inset), box, style = stroke)
        }
        ZText("$percent%", TextKind.MonoMeta, tone)
    }
}
