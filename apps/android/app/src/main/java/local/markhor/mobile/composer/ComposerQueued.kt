package local.markhor.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.QueuedMessage
import local.markhor.mobile.core.SendResolution
import local.markhor.mobile.core.SendState
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* buttons come from core resolutions */
@Composable
fun ComposerQueued(
    queued: List<QueuedMessage>,
    onResolve: (String, SendResolution) -> Unit,
    onSendNow: (String) -> Unit,
    onEdit: (QueuedMessage) -> Unit,
    onEditQueued: (QueuedMessage) -> Unit,
) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Column(Modifier.fillMaxWidth().padding(horizontal = 12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        queued.forEach { message ->
            Row(
                Modifier.fillMaxWidth().background(colors.panel, shape).border(1.dp, colors.line, shape).padding(start = 12.dp, end = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ZText(queuedLine(message), TextKind.Meta, colors.muted, Modifier.weight(1f), maxLines = 1)

                if (message.canSendNow) {
                    Action("Send now") { onSendNow(message.commandId) }
                }

                if (canEdit(message)) {
                    Action("Edit") { onEdit(message) }
                }

                if (message.state == SendState.QUEUED) {
                    Action("Edit") { onEditQueued(message) }
                }

                message.resolutions.forEach { action ->
                    Action(resolutionLabel(action, message.state)) { onResolve(message.commandId, action) }
                }
            }
        }
    }
}

fun canEdit(message: QueuedMessage): Boolean = message.state == SendState.REJECTED

fun editedText(current: String, held: String): String =
    if (current.isEmpty()) held else current + "\n" + held

fun resolutionLabel(action: SendResolution, state: SendState): String = when (action) {
    SendResolution.RETRY -> "Retry"
    SendResolution.MARK_DONE -> "Mark done"
    SendResolution.SEND_AS_NEW -> "Send again"
    SendResolution.CANCEL -> if (state == SendState.QUEUED) "Remove" else "Cancel"
    SendResolution.STOP -> "Stop"
    SendResolution.DISCARD -> "Discard"
}

private fun queuedLine(message: QueuedMessage): String {
    val files = if (message.attachments > 0u) " (+${message.attachments} files)" else ""
    val note = when (message.state) {
        SendState.FAILED -> "Run failed. "
        SendState.UNCONFIRMED -> "Not confirmed. "
        SendState.REJECTED -> "${message.problem ?: "Not sent"}. "
        SendState.CHECKING -> "Checking. "
        SendState.DISPATCH_UNKNOWN -> "May have run. "
        else -> ""
    }

    return note + message.text + files
}

@Composable
private fun Action(label: String, onClick: () -> Unit) {
    ZText(label, TextKind.MetaStrong, Design.colors.text, Modifier.clickable(role = Role.Button, onClick = onClick).padding(horizontal = 10.dp, vertical = 14.dp))
}
