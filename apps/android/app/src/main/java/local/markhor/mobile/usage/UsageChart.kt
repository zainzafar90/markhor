package local.markhor.mobile.usage

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.UsageLimit
import local.markhor.mobile.design.Design

private const val WarnLine = 0.75f
private const val CriticalLine = 0.9f

fun chartFractions(limits: List<UsageLimit>): List<Float> =
    limits.map { (it.percent.toFloat() / 100f).coerceIn(0f, 1f) }

fun chartSummary(limits: List<UsageLimit>): String =
    limits.joinToString(", ") { "${it.label} ${it.percent} percent" }

/* one column per limit, guide lines at the warning levels */
@Composable
fun UsageChart(limits: List<UsageLimit>) {
    val colors = Design.colors
    val fractions = chartFractions(limits)

    Canvas(Modifier.fillMaxWidth().height(72.dp).semantics { contentDescription = "Usage by limit: ${chartSummary(limits)}" }) {
        val slot = size.width / fractions.size.coerceAtLeast(1)
        val bar = (slot * 0.5f).coerceAtMost(28.dp.toPx())
        val radius = CornerRadius(2.dp.toPx())

        listOf(WarnLine, CriticalLine).forEach { line ->
            val y = size.height * (1f - line)

            drawLine(colors.line, Offset(0f, y), Offset(size.width, y), strokeWidth = 1.dp.toPx())
        }

        fractions.forEachIndexed { index, fraction ->
            val height = size.height * fraction
            val left = slot * index + (slot - bar) / 2f

            drawRoundRect(colors.raised, Offset(left, 0f), Size(bar, size.height), radius)
            drawRoundRect(meterTone(limits[index].level, colors), Offset(left, size.height - height), Size(bar, height), radius)
        }
    }
}
