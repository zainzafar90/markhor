/* Derived from Zeron (MIT, © 2026 Wing) */
package local.markhor.mobile.deck

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText
import local.markhor.mobile.design.flatPanel

/* three lines: project and time, title, status and detail */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun DeckCard(
    card: InboxCard,
    nowMs: Long,
    shelved: Boolean,
    open: Boolean,
    onOpen: () -> Unit,
    onPeek: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val shape = RoundedCornerShape(Design.radii.card.dp)
    val detail = cardDetail(card)

    Column(
        modifier = modifier
            .fillMaxWidth()
            .flatPanel(line = if (open) Design.colors.accent else Design.colors.line)
            .clip(shape)
            .combinedClickable(role = Role.Button, onClick = onOpen, onLongClick = onPeek)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(5.dp),
    ) {
        DeckCardHead(card, nowMs, markUp = detail?.review == true)
        ZText(card.title, TextKind.Card, Design.colors.text, maxLines = 2)
        DeckCardFoot(card, shelved, detail)

        if (detail != null && reasonOwnsLine(detail)) {
            ZText(detail.text, TextKind.Meta, Design.colors.failed, maxLines = 3)
        }
    }
}

@Composable
private fun DeckCardHead(card: InboxCard, nowMs: Long, markUp: Boolean) {
    val colors = Design.colors
    val since = if (card.status == CardStatus.NEEDS_YOU) card.waitingSinceMs ?: card.activeAtMs else card.activeAtMs

    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        ProjectMark(card.projectId, card.projectName)
        ZText(card.projectName ?: "No project", TextKind.Meta, colors.muted, Modifier.weight(1f), maxLines = 1)

        if (markUp) {
            AgentMark(card.agent, Modifier.padding(end = 4.dp))
        }

        if (card.unread) {
            Spacer(Modifier.size(6.dp).background(colors.text, CircleShape))
        }

        ZText(agoText(nowMs, since), TextKind.MonoMeta, colors.faint)
    }
}
