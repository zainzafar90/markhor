package local.markhor.mobile.deck

import androidx.compose.animation.core.animate
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Haptic
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.LocalHaptics
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText
import kotlin.math.abs
import kotlin.math.roundToInt

data class SwipeAction(val label: String, val icon: Icon, val run: () -> Unit)

/* left reveals one action, right the other; release past the line fires it */
@Composable
fun DeckSwipe(
    left: SwipeAction,
    right: SwipeAction,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    val haptics = LocalHaptics.current
    val line = with(LocalDensity.current) { 96.dp.toPx() }
    var x by remember { mutableFloatStateOf(0f) }
    var armed by remember { mutableStateOf(false) }
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Box(
        modifier
            .fillMaxWidth()
            .semantics { customActions = listOf(left.asAccessibility(), right.asAccessibility()) },
    ) {
        if (x != 0f) {
            SwipeReveal(if (x < 0f) left else right, x < 0f, Modifier.matchParentSize(), shape)
        }

        Box(
            Modifier
                .offset { IntOffset(x.roundToInt(), 0) }
                .draggable(
                    orientation = Orientation.Horizontal,
                    state = rememberDraggableState { delta ->
                        x = (x + delta).coerceIn(-line * 1.6f, line * 1.6f)

                        val past = abs(x) > line

                        if (past && !armed) {
                            haptics.play(Haptic.Tick)
                        }

                        armed = past
                    },
                    onDragStopped = {
                        val fired = x

                        armed = false
                        animate(initialValue = fired, targetValue = 0f) { value, _ -> x = value }

                        when {
                            fired < -line -> left.run()
                            fired > line -> right.run()
                        }
                    },
                ),
        ) { content() }
    }
}

@Composable
private fun SwipeReveal(action: SwipeAction, atEnd: Boolean, modifier: Modifier, shape: RoundedCornerShape) {
    val colors = Design.colors

    Row(
        modifier.background(colors.raised, shape).padding(horizontal = 20.dp),
        horizontalArrangement = if (atEnd) Arrangement.End else Arrangement.Start,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ZIcon(action.icon, colors.text)
        ZText(action.label, TextKind.MetaStrong, colors.text, Modifier.padding(start = 8.dp))
    }
}

private fun SwipeAction.asAccessibility() = CustomAccessibilityAction(label) {
    run()
    true
}
