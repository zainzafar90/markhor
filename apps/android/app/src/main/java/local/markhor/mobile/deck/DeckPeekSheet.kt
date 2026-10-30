package local.markhor.mobile.deck

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.design.ButtonKind
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.SheetHeader
import local.markhor.mobile.design.StatusRing
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZButton
import local.markhor.mobile.design.ZSheet
import local.markhor.mobile.design.ZText

/* peek: what the list knows; the last exchange arrives with chat */
@Composable
fun DeckPeekSheet(card: InboxCard, actions: DeckActions, onClose: () -> Unit) {
    val colors = Design.colors

    ZSheet(onClose) {
        SheetHeader(card.title, card.projectName, onClose)

        Column(
            Modifier.padding(horizontal = 20.dp).padding(bottom = 24.dp).navigationBarsPadding(),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                StatusRing(card.status, stepFraction(card), false, colors.panel)
                ZText(statusWord(card.status), TextKind.Body, colors.text)
            }

            PeekDetail(card, actions)

            PeekActions(card, actions)
        }
    }
}

@Composable
private fun PeekActions(card: InboxCard, actions: DeckActions) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        if (card.status == CardStatus.WORKING) {
            ZButton("Stop", ButtonKind.Secondary, { actions.stop(card) }, Modifier.weight(1f))
        }

        ZButton("Shelve", ButtonKind.Secondary, { actions.shelve(card) }, Modifier.weight(1f))

        if (card.status != CardStatus.WORKING && (card.unread || card.status != CardStatus.NEEDS_YOU)) {
            ZButton("Mark seen", ButtonKind.Secondary, { actions.markSeen(card) }, Modifier.weight(1f))
        }
    }
}

@Composable
private fun PeekDetail(card: InboxCard, actions: DeckActions) {
    val detail = cardDetail(card) ?: return
    val tone = if (detail.tone == DetailTone.Failed) Design.colors.failed else Design.colors.text

    ZText(detail.text, TextKind.Body, tone)

    if (detail.review) {
        ZButton("Review", ButtonKind.Primary, { actions.review(card) }, Modifier.fillMaxWidth())
    }
}
