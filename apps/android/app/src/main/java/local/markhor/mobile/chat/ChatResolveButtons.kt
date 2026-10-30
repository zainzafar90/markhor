package local.markhor.mobile.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import local.markhor.mobile.composer.ComposerChip
import local.markhor.mobile.composer.resolutionLabel
import local.markhor.mobile.core.SendResolution
import local.markhor.mobile.core.SendState

/* the contract's allowed actions per send state */
fun rowResolutions(state: SendState): List<SendResolution> = when (state) {
    SendState.SENDING -> listOf(SendResolution.STOP)
    SendState.UNCONFIRMED -> listOf(SendResolution.RETRY, SendResolution.DISCARD)
    SendState.FAILED, SendState.INTERRUPTED -> listOf(SendResolution.RETRY)
    SendState.DISPATCH_UNKNOWN -> listOf(SendResolution.MARK_DONE, SendResolution.SEND_AS_NEW, SendResolution.CANCEL)
    SendState.UNKNOWN_REPLACED -> listOf(SendResolution.MARK_DONE, SendResolution.CANCEL)
    else -> emptyList()
}

@Composable
fun ResolveButtons(actions: List<SendResolution>, state: SendState, commandId: String, rowActions: ChatRowActions) {
    if (actions.isEmpty()) {
        return
    }

    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        actions.forEach { action ->
            ComposerChip(resolutionLabel(action, state), { rowActions.resolve(commandId, action) })
        }
    }
}
