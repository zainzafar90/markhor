package local.zenro.mobile.chat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.zenro.mobile.core.AskState
import local.zenro.mobile.core.RowBody
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText

@Composable
fun ChatApprovalRow(body: RowBody.Approval, actions: ChatRowActions) {
    val pending = body.state == AskState.PENDING

    AskCard(pending, if (pending) "Needs your OK" else askWord(body.state), if (pending) { { actions.approval(body.conversationId) } } else null) {
        ZText(body.toolName, TextKind.MetaStrong, Design.colors.text, maxLines = 1)
        ZText(body.summary, TextKind.MonoMeta, Design.colors.muted, maxLines = 3)
    }
}

@Composable
fun ChatQuestionRow(body: RowBody.Question, actions: ChatRowActions) {
    val pending = body.state == AskState.PENDING

    AskCard(pending, if (pending) "Needs your answer" else askWord(body.state), if (pending) { { actions.question(body.conversationId) } } else null) {
        ZText(body.headline, TextKind.Body, Design.colors.text, maxLines = 3)
    }
}

@Composable
private fun AskCard(pending: Boolean, word: String, onClick: (() -> Unit)?, content: @Composable () -> Unit) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)
    val edge: Color = if (pending) colors.needsYou else colors.line
    val tap = if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier

    Column(
        Modifier.fillMaxWidth().clip(shape).background(colors.panel, shape).border(1.dp, edge, shape).then(tap).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        ZText(word, TextKind.Caption, if (pending) colors.needsYou else colors.faint)
        content()
    }
}

private fun askWord(state: AskState): String = when (state) {
    AskState.PENDING -> "Pending"
    AskState.ALLOWED -> "Allowed"
    AskState.DENIED -> "Denied"
    AskState.ANSWERED -> "Answered"
    AskState.SKIPPED -> "Skipped"
    AskState.EXPIRED -> "Expired"
}
