package local.markhor.mobile.composer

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
import local.markhor.mobile.core.ComposerState
import local.markhor.mobile.core.SendMode
import local.markhor.mobile.core.SteerAvailability
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

fun steerReady(state: ComposerState): Boolean = state.steer is SteerAvailability.Ready

fun chosenMode(model: ComposerModel, state: ComposerState?): SendMode {
    val wanted = model.mode ?: state?.defaultMode ?: SendMode.QUEUE

    return if (wanted == SendMode.STEER && (state == null || !steerReady(state))) SendMode.QUEUE else wanted
}

@Composable
fun ComposerQuickChips(model: ComposerModel, state: ComposerState?, onSent: () -> Unit) {
    Row(Modifier.padding(start = 12.dp, top = 10.dp, end = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        ComposerChip("Yes, …", { model.prefill("Yes, ") })
        ComposerChip("Continue", if (state?.canSend == true) { { model.sendText("Continue", chosenMode(model, state), onSent) } } else null)
    }
}
