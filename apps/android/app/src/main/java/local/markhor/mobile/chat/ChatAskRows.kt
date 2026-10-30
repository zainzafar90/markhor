package local.markhor.mobile.chat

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
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.AskState
import local.markhor.mobile.core.RowBody
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.Icon
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZIcon
import local.markhor.mobile.design.ZText

@Composable
fun ChatApprovalRow(body: RowBody.Approval, actions: ChatRowActions) {
    val pending = body.state == AskState.PENDING

    AskCard(Icon.Shield, "Allow ${body.toolName}?", body.summary, body.state, actions.updating()) {
        if (pending) actions.approval(body.conversationId)
    }
}

@Composable
fun ChatQuestionRow(body: RowBody.Question, actions: ChatRowActions) {
    val pending = body.state == AskState.PENDING

    AskCard(Icon.Help, body.headline, null, body.state, actions.updating()) {
        if (pending) actions.question(body.conversationId)
    }
}

@Composable
private fun AskCard(icon: Icon, title: String, summary: String?, state: AskState, updating: Boolean, onClick: () -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)
    val pending = state == AskState.PENDING
    val tap = if (pending && !updating) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier

    Row(
        Modifier.fillMaxWidth().clip(shape).background(colors.panel, shape)
            .border(1.dp, if (pending) colors.needsYou else colors.line, shape).then(tap).padding(12.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ZIcon(icon, if (pending) colors.needsYou else colors.faint, Modifier.padding(top = 1.dp), size = 18.dp)

        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            ZText(title, TextKind.BodyStrong, colors.text, maxLines = 3)
            summary?.let { ZText(it, TextKind.MonoMeta, colors.muted, maxLines = 3) }
            ZText(if (pending && updating) "Updating…" else askLine(state), TextKind.Meta, if (pending && !updating) colors.needsYou else colors.faint)
        }
    }
}

fun askLine(state: AskState): String = when (state) {
    AskState.PENDING -> "Needs you. Tap to review"
    AskState.ALLOWED -> "Allowed"
    AskState.DENIED -> "Denied"
    AskState.ANSWERED -> "Answered"
    AskState.SKIPPED -> "Skipped"
    AskState.EXPIRED -> "Expired"
}
