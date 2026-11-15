/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import local.markhor.mobile.core.ChatRow
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.design.ChatTextScale
import local.markhor.mobile.design.LocalTextSize
import local.markhor.mobile.design.LocalToolDisplay
import local.markhor.mobile.design.ToolDisplay
import local.markhor.mobile.design.hidesTools

/* reversed list: tail is item 0 */
@Composable
fun ChatRowList(
    chat: ChatModel,
    actions: ChatActions,
    rowActions: ChatRowActions,
    state: LazyListState,
    tail: TailState,
    modifier: Modifier = Modifier,
    statusShown: Boolean = false,
    status: @Composable () -> Unit = {},
) {
    val mode = LocalToolDisplay.current
    val display by remember(chat.keys, mode) {
        derivedStateOf { displayKeys(chat, mode) }
    }

    TailFollow(display, state, tail)
    OlderLoader(chat, actions, display.size, state)

    LazyColumn(
        modifier = modifier,
        state = state,
        reverseLayout = true,
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        if (statusShown) {
            item(key = STATUS_KEY) { status() }
        }

        items(display, key = { it }) { key ->
            chat.row(key)?.let { ChatTextScale(LocalTextSize.current) { ChatRowView(it, rowActions) } }
        }
    }
}

class TailState {
    var following by mutableStateOf(true)
    var unseen by mutableIntStateOf(0)
}

@Composable
private fun TailFollow(display: List<String>, state: LazyListState, tail: TailState) {
    val newest = display.firstOrNull()
    var previous by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(state) {
        snapshotFlow { state.isScrollInProgress }.collect { scrolling ->
            if (!scrolling) {
                tail.following = atTail(state.firstVisibleItemIndex, state.firstVisibleItemScrollOffset)
                if (tail.following) tail.unseen = 0
            }
        }
    }

    LaunchedEffect(newest) {
        val old = previous

        previous = newest

        val added = if (old == null || newest == old) 0 else display.indexOf(old)

        if (added <= 0) {
            return@LaunchedEffect
        }

        when (tailMove(tail.following && !state.isScrollInProgress, grew = true)) {
            TailMove.Follow -> state.scrollToItem(0)
            TailMove.Pill -> tail.unseen += added
            TailMove.Stay -> Unit
        }
    }
}

@Composable
private fun OlderLoader(chat: ChatModel, actions: ChatActions, total: Int, state: LazyListState) {
    val scope = rememberCoroutineScope()
    val size by rememberUpdatedState(total)
    var loading by remember { mutableStateOf(false) }

    LaunchedEffect(state, chat) {
        snapshotFlow { state.layoutInfo.visibleItemsInfo.lastOrNull()?.index ?: -1 }.collect { last ->
            if (shouldLoadOlder(last, size, chat.hasOlder, loading)) {
                loading = true
                scope.launch {
                    if (actions.loadOlder().isFailure) delay(2_000)
                    loading = false
                }
            }
        }
    }
}

const val STATUS_KEY = "status-line"

/* what the list shows, newest first */
fun displayKeys(chat: ChatModel, mode: ToolDisplay): List<String> =
    chat.keys.filter { !hiddenRow(chat.row(it), mode) }.asReversed()

private fun hiddenRow(row: ChatRow?, mode: ToolDisplay): Boolean =
    (row?.body as? RowBody.ToolGroup)?.let { hidesTools(mode, it.tools) } ?: false
