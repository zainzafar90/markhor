package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.StatusRing

private const val RESISTANCE = 0.5f

/* flat pull-to-refresh: a turning ring above the list, no spinner chrome */
@Composable
fun DeckRefresh(refreshing: Boolean, onRefresh: () -> Unit, content: @Composable () -> Unit) {
    val line = with(LocalDensity.current) { 72.dp.toPx() }
    var pull by remember { mutableFloatStateOf(0f) }
    val connection = remember(line, onRefresh) { PullConnection(line, { pull }, { pull = it }, onRefresh) }
    val shown = if (refreshing) line else pull

    Box(Modifier.nestedScroll(connection)) {
        Box(Modifier.fillMaxWidth().padding(top = 8.dp), contentAlignment = Alignment.TopCenter) {
            if (shown > 0f) {
                StatusRing(CardStatus.WORKING, null, false, Design.colors.card, Modifier.graphicsLayer { alpha = (shown / line).coerceIn(0f, 1f) })
            }
        }

        Box(Modifier.graphicsLayer { translationY = shown * 0.6f }) { content() }
    }
}

private class PullConnection(
    private val line: Float,
    private val read: () -> Float,
    private val write: (Float) -> Unit,
    private val onRefresh: () -> Unit,
) : NestedScrollConnection {
    override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
        if (read() <= 0f || available.y >= 0f) {
            return Offset.Zero
        }

        val next = (read() + available.y).coerceAtLeast(0f)
        val used = next - read()

        write(next)

        return Offset(0f, used)
    }

    override fun onPostScroll(consumed: Offset, available: Offset, source: NestedScrollSource): Offset {
        if (source != NestedScrollSource.UserInput || available.y <= 0f) {
            return Offset.Zero
        }

        write(read() + available.y * RESISTANCE)

        return Offset(0f, available.y)
    }

    override suspend fun onPreFling(available: Velocity): Velocity {
        if (read() >= line) {
            onRefresh()
        }

        write(0f)

        return Velocity.Zero
    }
}
