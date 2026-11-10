package local.markhor.mobile.app

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.saveable.SaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.chat.ChatScreen
import local.markhor.mobile.composer.ComposerModel
import local.markhor.mobile.composer.LiveComposers
import local.markhor.mobile.deck.DeckScreen
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.servers.ChatRef

private val LIST_WIDTH = 380.dp

/* inbox fixed width; open chat fills rest */
@Composable
fun SplitPanes(
    model: MarkhorModel,
    launch: Launch,
    sheet: Sheet,
    onSheet: (Sheet) -> Unit,
    open: ChatRef?,
    staged: Pair<String, ChatRef>?,
    holder: SaveableStateHolder,
    onChat: (ChatRef?) -> Unit,
    live: LiveComposers<ComposerModel>,
    inspector: Boolean,
) {
    val colors = Design.colors

    Row(Modifier.fillMaxSize()) {
        Box(Modifier.width(LIST_WIDTH).fillMaxHeight()) {
            holder.SaveableStateProvider("deck") { DeckScreen(model, sheet, onSheet, onChat = { onChat(it) }, openRef = open) }
        }

        Box(Modifier.width(1.dp).fillMaxHeight().background(colors.line))

        Box(Modifier.weight(1f).fillMaxHeight()) {
            if (open == null) {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    ZText("Pick a chat", TextKind.Body, colors.faint)
                }
            } else {
                ChatScreen(
                    model, open, launch.probe, staged?.takeIf { it.second == open }?.first,
                    onBack = { onChat(null) }, onOpenChat = { onChat(it) }, showBack = false, live = live, inspector = inspector,
                )
            }
        }
    }
}
