package local.markhor.mobile.chat

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design

/* three accent dots; still without motion */
@Composable
fun ChatWaitMark(still: Boolean) {
    val accent = Design.colors.accent
    val pulse = if (still) null else rememberInfiniteTransition(label = "wait").animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(1200, easing = LinearEasing), RepeatMode.Restart),
        label = "phase",
    )

    Canvas(Modifier.size(14.dp)) {
        val dot = 1.8.dp.toPx()

        repeat(3) { index ->
            val alpha = if (pulse == null) 1f else dotAlpha(pulse.value, index)

            drawCircle(accent.copy(alpha = alpha), dot, Offset(dot + index * 5.dp.toPx(), size.height / 2))
        }
    }
}

/* 0.3 to 1 and back, each dot a quarter late */
fun dotAlpha(phase: Float, index: Int): Float {
    val at = (phase - index * 0.25f + 1f) % 1f

    return when {
        at < 0.25f -> 0.3f + 0.7f * (at / 0.25f)
        at < 0.5f -> 1f - 0.7f * ((at - 0.25f) / 0.25f)
        else -> 0.3f
    }
}
