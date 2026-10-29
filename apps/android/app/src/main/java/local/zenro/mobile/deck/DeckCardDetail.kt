package local.zenro.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.zenro.mobile.core.CardStatus
import local.zenro.mobile.core.InboxCard
import local.zenro.mobile.design.ButtonKind
import local.zenro.mobile.design.Design
import local.zenro.mobile.design.TextKind
import local.zenro.mobile.design.ZButton
import local.zenro.mobile.design.ZText

/* the last card line depends on status; Allow never appears here */
@Composable
fun DeckCardDetail(card: InboxCard, onReview: () -> Unit) {
    val colors = Design.colors
    val ask = card.ask
    val reason = card.failReason
    val changes = card.changes

    when {
        card.status == CardStatus.NEEDS_YOU && ask != null -> Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            ZText(ask.label, TextKind.Meta, colors.text, Modifier.weight(1f), maxLines = 2)
            ZButton("Review", ButtonKind.Secondary, onReview, Modifier.defaultMinSize(minHeight = 40.dp))
        }
        card.status == CardStatus.FAILED && reason != null ->
            ZText(reason, TextKind.Meta, colors.failed, maxLines = 2)
        changes != null && card.status == CardStatus.DONE -> Row(
            Modifier.padding(top = 2.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            ZText("+${changes.added}", TextKind.MonoMeta, colors.done)
            ZText("−${changes.removed}", TextKind.MonoMeta, colors.failed)
        }
    }
}
