/* Derived from Zeron (MIT, © 2026 Wing) */
package local.zenro.mobile.deck

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.background
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import local.zenro.mobile.core.CardStatus
import local.zenro.mobile.core.InboxCard
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZText
import local.zenro.mobile.design.flatPanel

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun DeckCard(
    card: InboxCard,
    nowMs: Long,
    shelved: Boolean,
    onOpen: () -> Unit,
    onPeek: () -> Unit,
    onReview: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = Design.colors
    val shape = RoundedCornerShape(Design.radii.card.dp)

    Column(
        modifier = modifier
            .fillMaxWidth()
            .flatPanel()
            .clip(shape)
            .combinedClickable(role = Role.Button, onClick = onOpen, onLongClick = onPeek)
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        DeckCardHead(card, nowMs)
        ZText(card.title, TextKind.Card, colors.text, maxLines = 2)
        DeckCardFoot(card, shelved)
        DeckCardDetail(card, onReview)
    }
}

@Composable
private fun DeckCardHead(card: InboxCard, nowMs: Long) {
    val colors = Design.colors
    val since = if (card.status == CardStatus.NEEDS_YOU) card.waitingSinceMs ?: card.activeAtMs else card.activeAtMs

    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        ProjectMark(card.projectId)
        ZText(card.projectName ?: "No project", TextKind.Meta, colors.muted, Modifier.weight(1f), maxLines = 1)

        if (card.unread) {
            Spacer(Modifier.size(6.dp).background(colors.text, CircleShape))
        }

        ZText(agoText(nowMs, since), TextKind.MonoMeta, colors.faint)
    }
}
