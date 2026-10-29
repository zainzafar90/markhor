package local.zenro.mobile.composer

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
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
import local.zenro.mobile.core.SendResolution
import local.zenro.mobile.core.SteerAvailability
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.Icon
import local.zenro.mobile.design.ZIcon
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText

fun CoroutineScope.launchSendNow(actions: ChatActions, id: String, runId: String?) {
    launch { actions.sendNow(id, runId) }
}

fun CoroutineScope.launchResolve(actions: ChatActions, id: String, action: SendResolution) {
    launch { actions.resolve(id, action) }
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
        Modifier.padding(4.dp).size(44.dp).clip(CircleShape)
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
    val steer = state.steer

    Column(Modifier.padding(horizontal = 12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            ModeToggle(picked, steer, onPick = { model.mode = it })

            Spacer(Modifier.weight(1f))

            if (state.stopRunId != null) {
                ComposerChip(if (state.stopping) "Stopping…" else "Stop", if (state.stopping) null else onStop, tone = Design.colors.failed)
            }
        }

        if (steer is SteerAvailability.Off) {
            ZText(steer.reason, TextKind.Meta, Design.colors.faint, maxLines = 1)
        }
    }
}

/* two segments in one pill; Steer is muted unless the core says Ready */
@Composable
private fun ModeToggle(picked: SendMode, steer: SteerAvailability, onPick: (SendMode) -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.chip.dp)

    Row(Modifier.clip(shape).background(colors.panel, shape).border(1.dp, colors.line, shape)) {
        Segment("Queue", picked == SendMode.QUEUE, true) { onPick(SendMode.QUEUE) }

        if (steer !is SteerAvailability.Hidden) {
            Segment("Steer", picked == SendMode.STEER, steer is SteerAvailability.Ready) { onPick(SendMode.STEER) }
        }
    }
}

@Composable
private fun Segment(label: String, selected: Boolean, enabled: Boolean, onClick: () -> Unit) {
    val colors = Design.colors
    val ink = if (!enabled) colors.faint else if (selected) colors.text else colors.muted

    Box(
        Modifier.defaultMinSize(minWidth = 64.dp, minHeight = 36.dp).background(if (selected) colors.raised else colors.panel)
            .clickable(enabled = enabled, role = Role.RadioButton, onClick = onClick).padding(horizontal = 14.dp),
        contentAlignment = Alignment.Center,
    ) {
        ZText(label, TextKind.MetaStrong, ink, maxLines = 1)
    }
}

@Composable
fun ComposerQuickChips(model: ComposerModel, state: ComposerState?, onSent: () -> Unit) {
    Row(Modifier.padding(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        ComposerChip("Yes, …", { model.prefill("Yes, ") })
        ComposerChip("Continue", if (state?.canSend == true) { { model.sendText("Continue", chosenMode(model, state), onSent) } } else null)
    }
}
