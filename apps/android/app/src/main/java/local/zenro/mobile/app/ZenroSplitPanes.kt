package local.zenro.mobile.app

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
import local.zenro.mobile.chat.ChatScreen
import local.zenro.mobile.composer.ComposerModel
import local.zenro.mobile.composer.LiveComposers
import local.zenro.mobile.deck.DeckScreen
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText

private val LIST_WIDTH = 380.dp

/* inbox at a fixed width, the open chat filling the rest */
@Composable
fun SplitPanes(
    model: ZenroModel,
    launch: Launch,
    sheet: Sheet,
    onSheet: (Sheet) -> Unit,
    open: String?,
    staged: Pair<String, String>?,
    holder: SaveableStateHolder,
    onChat: (String?) -> Unit,
    live: LiveComposers<ComposerModel>,
) {
    val colors = Design.colors

    Row(Modifier.fillMaxSize()) {
        Box(Modifier.width(LIST_WIDTH).fillMaxHeight()) {
            holder.SaveableStateProvider("deck") { DeckScreen(model, sheet, onSheet, onChat = { onChat(it) }, openId = open) }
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
                    onBack = { onChat(null) }, onOpenChat = { onChat(it) }, showBack = false, live = live,
                )
            }
        }
    }
}
