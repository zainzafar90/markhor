package local.markhor.mobile.deck

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.design.AgentMark
import local.markhor.mobile.design.Design
import local.markhor.mobile.design.DesignColors
import local.markhor.mobile.design.StatusRing
import local.markhor.mobile.design.TextKind
import local.markhor.mobile.design.ZText

fun statusWord(status: CardStatus): String = when (status) {
    CardStatus.QUEUED -> "Queued"
    CardStatus.WORKING -> "Working"
    CardStatus.NEEDS_YOU -> "Needs you"
    CardStatus.DONE -> "Done"
    CardStatus.FAILED -> "Failed"
    CardStatus.STOPPED -> "Stopped"
    CardStatus.IDLE -> "Idle"
}

fun stepFraction(card: InboxCard): Float? {
    if (card.stepsTotal == 0u) {
        return null
    }

    return card.stepsDone.toFloat() / card.stepsTotal.toFloat()
}

@Composable
fun DeckCardFoot(card: InboxCard, shelved: Boolean, detail: CardDetail?) {
    val colors = Design.colors
    val fraction = stepFraction(card)
    val inline = detail?.takeUnless { reasonOwnsLine(it) }
    val review = detail?.review == true

    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        StatusRing(card.status, fraction, shelved, cut = colors.card, size = 15.dp)
        ZText(if (shelved) "Shelved" else statusWord(card.status), TextKind.Meta, colors.muted, maxLines = 1)

        if (inline != null) {
            ZText("\u00B7", TextKind.Meta, colors.faint)
            ZText(inline.text, TextKind.Meta, detailInk(inline, colors), Modifier.weight(1f), maxLines = 1)
        }

        DeckCardCounts(card)

        if (fraction != null && card.status == CardStatus.WORKING) {
            StepsBar(fraction, Modifier.width(56.dp))
            ZText("${card.stepsDone}/${card.stepsTotal}", TextKind.MonoMeta, colors.faint)
        }

        if (inline == null) {
            Box(Modifier.weight(1f))
        }

        if (review) {
            ReviewChip()
        } else {
            AgentMark(card.agent)
        }
    }
}

private fun detailInk(detail: CardDetail, colors: DesignColors) =
    if (detail.tone == DetailTone.Failed) colors.failed else colors.muted

@Composable
private fun StepsBar(fraction: Float, modifier: Modifier) {
    val colors = Design.colors
    val shape = RoundedCornerShape(2.dp)

    Box(modifier.height(4.dp).background(colors.raised, shape)) {
        Box(Modifier.fillMaxHeight().fillMaxWidth(fraction.coerceIn(0f, 1f)).background(colors.accent, shape))
    }
}
