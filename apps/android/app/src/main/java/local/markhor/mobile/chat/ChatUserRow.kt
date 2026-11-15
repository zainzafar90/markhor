package local.markhor.mobile.chat

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.core.SendState
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun ChatUserRow(body: RowBody.User, actions: ChatRowActions) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)
    val failed = body.state in listOf(SendState.FAILED, SendState.INTERRUPTED, SendState.UNCONFIRMED, SendState.REJECTED, SendState.DISPATCH_UNKNOWN)
    val limit = (LocalConfiguration.current.screenWidthDp * 0.85f).dp

    val pictures = body.attachments.filter { it.isImage }
    val files = body.attachments.filterNot { it.isImage }

    Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (pictures.isNotEmpty()) {
            ChatImageGrid(pictures, actions, Modifier.widthIn(max = limit))
        }

        if (body.text.isNotEmpty() || files.isNotEmpty()) {
            Column(
                Modifier.widthIn(max = limit).clip(shape)
                    .background(colors.raised, shape)
                    .border(1.dp, if (failed) colors.failed else colors.line, shape)
                    .combinedClickable(
                        onClick = { },
                        onLongClick = { actions.copy(body.text) },
                    )
                    .padding(horizontal = 14.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                if (body.text.isNotEmpty()) {
                    ZText(body.text, TextKind.ChatBody, colors.text)
                }

                files.forEach { ZText(it.name, TextKind.MonoMeta, colors.muted, maxLines = 1) }
            }
        }

        sendStateWord(body.state)?.let { (word, tone) -> ZText(word, TextKind.Meta, tone(colors)) }
        body.recovery.forEach { ZText(it, TextKind.Meta, colors.muted) }
        body.commandId?.let { id -> ResolveButtons(rowResolutions(body.state), body.state, id, actions) }
    }
}


fun sendStateWord(state: SendState): Pair<String, (local.markhor.mobile.design.DesignColors) -> Color>? = when (state) {
    SendState.SENDING -> "Sending…" to { it.muted }
    SendState.QUEUED -> "Queued" to { it.muted }
    SendState.STEERING -> "Steering" to { it.muted }
    SendState.FAILED -> "Run failed" to { it.failed }
    SendState.UNCONFIRMED -> "Not confirmed" to { it.needsYou }
    SendState.REJECTED -> "Not sent" to { it.needsYou }
    SendState.CHECKING -> "Checking…" to { it.muted }
    SendState.DISPATCH_UNKNOWN -> "May have run" to { it.needsYou }
    SendState.INTERRUPTED -> "Run interrupted" to { it.failed }
    SendState.CANCELLED -> "Cancelled" to { it.muted }
    SendState.SENT -> null
}
