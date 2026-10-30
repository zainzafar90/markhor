package local.markhor.mobile.usage

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.LimitLevel
import local.markhor.mobile.core.UsageLimit
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.DesignColors
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

fun meterTone(level: LimitLevel, colors: DesignColors): Color = when (level) {
    LimitLevel.OK -> colors.accent
    LimitLevel.WARNING -> colors.needsYou
    LimitLevel.CRITICAL -> colors.failed
}

fun resetLine(text: String): String = when {
    text.firstOrNull()?.isDigit() == true -> "Resets in $text"
    text == "reset" -> "Just reset"
    else -> "No reset time"
}

@Composable
fun UsageLimitRow(limit: UsageLimit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(2.dp)
    val fraction = (limit.percent.toFloat() / 100f).coerceIn(0f, 1f)

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            AgentMark(limit.agent)
            ZText(limit.label, TextKind.Body, colors.text, Modifier.weight(1f), maxLines = 1)
            ZText("${limit.percent}%", TextKind.Mono, colors.text)
        }

        Box(Modifier.fillMaxWidth().height(4.dp).background(colors.raised, shape)) {
            Box(Modifier.fillMaxHeight().fillMaxWidth(fraction).background(meterTone(limit.level, colors), shape))
        }

        ZText(resetLine(limit.resetText), TextKind.MonoMeta, colors.faint)
    }
}
