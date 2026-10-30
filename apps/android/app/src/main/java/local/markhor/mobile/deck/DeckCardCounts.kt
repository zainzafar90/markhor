package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

/* added and removed lines, only when the server knows them */
@Composable
fun DeckCardCounts(card: InboxCard) {
    val changes = card.changes

    if (card.status != CardStatus.DONE || changes == null) {
        return
    }

    val colors = Design.colors

    ZText("·", TextKind.Meta, colors.faint)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        ZText("+${changes.added}", TextKind.MonoMeta, colors.done)
        ZText("−${changes.removed}", TextKind.MonoMeta, colors.failed)
    }
}
