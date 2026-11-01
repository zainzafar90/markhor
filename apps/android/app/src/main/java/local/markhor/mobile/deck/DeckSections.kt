package local.markhor.mobile.deck

import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.InboxCard
import local.markhor.mobile.servers.ref

enum class DeckGroup(val title: String) {
    NeedsYou("Needs you"),
    Failed("Failed"),
    Working("Working"),
    DoneUnread("Done"),
    Earlier("Earlier"),
}

sealed interface DeckRow {
    val key: String

    data class Header(val group: DeckGroup, val count: Int, override val key: String) : DeckRow

    data class Item(val card: InboxCard) : DeckRow {
        override val key: String get() = card.ref().key
    }
}

fun groupOf(card: InboxCard): DeckGroup = when {
    card.status == CardStatus.NEEDS_YOU -> DeckGroup.NeedsYou
    card.status == CardStatus.FAILED -> DeckGroup.Failed
    card.status == CardStatus.WORKING || card.status == CardStatus.QUEUED -> DeckGroup.Working
    card.status == CardStatus.DONE && card.unread -> DeckGroup.DoneUnread
    else -> DeckGroup.Earlier
}

/* triage order kept; nothing is re-sorted */
fun deckRows(cards: List<InboxCard>): List<DeckRow> {
    val rows = mutableListOf<DeckRow>()
    val seen = mutableMapOf<DeckGroup, Int>()
    var index = 0

    while (index < cards.size) {
        val group = groupOf(cards[index])
        val run = cards.drop(index).takeWhile { groupOf(it) == group }
        val turn = seen.merge(group, 1, Int::plus) ?: 1

        rows += DeckRow.Header(group, run.size, key = "header:${group.name}:$turn")
        run.forEach { rows += DeckRow.Item(it) }
        index += run.size
    }

    return rows
}
