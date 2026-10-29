package local.zenro.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import local.zenro.mobile.chat.ChatActions
import local.zenro.mobile.core.ComposerState
import local.zenro.mobile.core.SendMode
import local.zenro.mobile.core.SteerAvailability
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Icon
import local.zenro.mobile.design.ZIcon

fun CoroutineScope.launchSendNow(actions: ChatActions, id: String) {
    launch { actions.sendNow(id) }
}

fun steerReady(state: ComposerState): Boolean = state.steer is SteerAvailability.Ready

fun chosenMode(model: ComposerModel, state: ComposerState?): SendMode {
    val wanted = model.mode ?: state?.defaultMode ?: SendMode.QUEUE

    return if (wanted == SendMode.STEER && (state == null || !steerReady(state))) SendMode.QUEUE else wanted
}

@Composable
fun ComposerSendButton(model: ComposerModel, state: ComposerState?, onSent: () -> Unit) {
    val colors = Design.colors
    val hasInput = model.text.isNotBlank() || model.readyIds.isNotEmpty()
    val enabled = state?.canSend == true && hasInput && !model.busy && !model.uploading

    Box(
        Modifier.padding(4.dp).size(48.dp).clip(CircleShape)
            .background(if (enabled) colors.text else colors.raised, CircleShape)
            .clickable(enabled = enabled, role = Role.Button) { model.send(chosenMode(model, state), onSent) }
            .semantics { contentDescription = "Send" },
        contentAlignment = Alignment.Center,
    ) {
        ZIcon(Icon.Send, if (enabled) colors.ground else colors.faint)
    }
}

@Composable
fun ComposerModeRow(model: ComposerModel, state: ComposerState, onStop: () -> Unit) {
    val picked = chosenMode(model, state)

    Row(Modifier.padding(horizontal = 12.dp).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        ComposerChip(if (picked == SendMode.QUEUE) "Queue  ✓" else "Queue", { model.mode = SendMode.QUEUE })

        when (val steer = state.steer) {
            is SteerAvailability.Ready -> ComposerChip(if (picked == SendMode.STEER) "Steer  ✓" else "Steer", { model.mode = SendMode.STEER })
            is SteerAvailability.Off -> ComposerChip("Steer: ${steer.reason}", null)
            is SteerAvailability.Hidden -> Unit
        }

        if (state.stopRunId != null) {
            ComposerChip(if (state.stopping) "Stopping…" else "Stop", if (state.stopping) null else onStop, tone = Design.colors.failed)
        }
    }
}

@Composable
fun ComposerQuickChips(model: ComposerModel, state: ComposerState?, onSent: () -> Unit) {
    Row(Modifier.padding(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        ComposerChip("Yes, …", { model.prefill("Yes, ") })
        ComposerChip("Continue", if (state?.canSend == true) { { model.sendText("Continue", chosenMode(model, state), onSent) } } else null)
    }
}
