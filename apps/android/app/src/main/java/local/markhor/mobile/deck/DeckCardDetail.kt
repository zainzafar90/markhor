package local.markhor.mobile.deck

import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard

enum class DetailTone { Muted, Failed }

/* the detail beside the status word; Allow never lives here */
data class CardDetail(val text: String, val tone: DetailTone, val review: Boolean)

const val InlineReasonLimit = 24

fun cardDetail(card: InboxCard): CardDetail? {
    val ask = card.ask
    val reason = card.failReason
    val note = card.unsentNote

    return when {
        ask != null -> CardDetail(ask.label, DetailTone.Muted, review = true)
        note != null -> CardDetail(note, DetailTone.Failed, review = false)
        card.status == CardStatus.FAILED && reason != null -> CardDetail(reason, DetailTone.Failed, review = false)
        else -> null
    }
}

/* a long reason gets its own line under the status line */
fun reasonOwnsLine(detail: CardDetail): Boolean =
    detail.tone == DetailTone.Failed && detail.text.length > InlineReasonLimit
