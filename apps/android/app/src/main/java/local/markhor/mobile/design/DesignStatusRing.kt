package local.markhor.mobile.design

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus

/* port of apps/web/src/status/status-ring.tsx, 16 unit viewBox */
@Composable
fun StatusRing(
    status: CardStatus,
    progress: Float?,
    shelved: Boolean,
    cut: Color,
    modifier: Modifier = Modifier,
    size: Dp = 16.dp,
) {
    val colors = Design.colors
    val tone = ringTone(status, colors)
    val turn = ringTurn(spinning = status == CardStatus.WORKING && progress == null && !shelved)

    Canvas(modifier.size(size).clearAndSetSemantics {}) {
        val unit = this.size.width / 16f

        when {
            shelved -> shelvedRing(tone, unit)
            else -> ringShape(status, progress, tone, cut, unit, turn)
        }
    }
}

private fun ringTone(status: CardStatus, colors: DesignColors): Color = when (status) {
    CardStatus.WORKING -> colors.working
    CardStatus.NEEDS_YOU -> colors.needsYou
    CardStatus.DONE -> colors.done
    CardStatus.FAILED -> colors.failed
    else -> colors.faint
}

@Composable
private fun ringTurn(spinning: Boolean): Float {
    if (!spinning || reduceMotion()) {
        return 0f
    }

    val transition = rememberInfiniteTransition(label = "ring-turn")
    val degrees by transition.animateFloat(
        initialValue = 0f,
        targetValue = 360f,
        animationSpec = infiniteRepeatable(tween(6000, easing = LinearEasing), RepeatMode.Restart),
        label = "ring-degrees",
    )

    return degrees
}

private fun DrawScope.ringShape(status: CardStatus, progress: Float?, tone: Color, cut: Color, unit: Float, turn: Float) {
    val stroke = Stroke(width = 1.5f * unit)
    val center = Offset(8f * unit, 8f * unit)

    when (status) {
        CardStatus.WORKING -> if (progress == null) dashedRing(tone, unit, turn) else pieRing(tone, progress, unit)
        CardStatus.NEEDS_YOU -> {
            drawCircle(tone, 6.25f * unit, center, style = stroke)
            drawCircle(tone, 2.6f * unit, center)
        }
        CardStatus.DONE, CardStatus.FAILED, CardStatus.STOPPED -> solidRing(status, tone, cut, unit)
        else -> drawCircle(tone, 6.25f * unit, center, style = stroke)
    }
}

private fun DrawScope.dashedRing(tone: Color, unit: Float, turn: Float) {
    val dash = PathEffect.dashPathEffect(floatArrayOf(3f * unit, 2.6f * unit))

    rotate(turn, Offset(8f * unit, 8f * unit)) {
        drawCircle(tone, 6.25f * unit, Offset(8f * unit, 8f * unit), style = Stroke(1.5f * unit, pathEffect = dash))
    }
}

private fun DrawScope.pieRing(tone: Color, progress: Float, unit: Float) {
    val fraction = progress.coerceIn(0f, 1f)
    val center = Offset(8f * unit, 8f * unit)

    drawCircle(tone, 6.25f * unit, center, style = Stroke(1.5f * unit))
    drawArc(
        color = tone,
        startAngle = -90f,
        sweepAngle = 360f * fraction,
        useCenter = true,
        topLeft = Offset(3f * unit, 3f * unit),
        size = Size(10f * unit, 10f * unit),
    )
}

private fun DrawScope.solidRing(status: CardStatus, tone: Color, cut: Color, unit: Float) {
    drawCircle(tone, 7f * unit, Offset(8f * unit, 8f * unit))
    drawPath(
        glyph(status, unit),
        color = cut,
        style = Stroke(width = 1.6f * unit, cap = StrokeCap.Round),
    )
}

private fun glyph(status: CardStatus, unit: Float): Path = Path().apply {
    fun move(x: Float, y: Float) = moveTo(x * unit, y * unit)
    fun line(x: Float, y: Float) = lineTo(x * unit, y * unit)

    when (status) {
        CardStatus.DONE -> {
            move(5f, 8.3f)
            line(7f, 10.3f)
            line(11f, 5.9f)
        }
        CardStatus.FAILED -> {
            move(5.6f, 5.6f)
            line(10.4f, 10.4f)
            move(10.4f, 5.6f)
            line(5.6f, 10.4f)
        }
        else -> {
            move(5.2f, 8f)
            line(10.8f, 8f)
        }
    }
}

private fun DrawScope.shelvedRing(tone: Color, unit: Float) {
    val dots = PathEffect.dashPathEffect(floatArrayOf(0.1f * unit, 3f * unit))

    drawCircle(
        tone,
        6.25f * unit,
        Offset(8f * unit, 8f * unit),
        style = Stroke(width = 1.8f * unit, cap = StrokeCap.Round, pathEffect = dots),
    )
}
