package local.markhor.mobile.deck

import local.markhor.mobile.core.CardStatus
import org.junit.Assert.assertEquals
import org.junit.Test

class DeckSectionsTest {
    @Test
    fun headersMarkRunsAndKeepCoreOrder() {
        val cards = listOf(
            card("a", CardStatus.NEEDS_YOU),
            card("b", CardStatus.NEEDS_YOU),
            card("c", CardStatus.FAILED),
            card("d", CardStatus.WORKING),
            card("e", CardStatus.DONE, unread = true),
            card("f", CardStatus.IDLE),
        )
        val rows = deckRows(cards)

        assertEquals(listOf("a", "b", "c", "d", "e", "f"), rows.filterIsInstance<DeckRow.Item>().map { it.card.id })
        assertEquals(
            listOf(DeckGroup.NeedsYou, DeckGroup.Failed, DeckGroup.Working, DeckGroup.DoneUnread, DeckGroup.Earlier),
            rows.filterIsInstance<DeckRow.Header>().map { it.group },
        )
    }

    @Test
    fun repeatedGroupsGetDistinctKeys() {
        val rows = deckRows(listOf(card("a", CardStatus.WORKING), card("b", CardStatus.IDLE), card("c", CardStatus.WORKING)))
        val keys = rows.map { it.key }

        assertEquals(keys.size, keys.toSet().size)
    }

    @Test
    fun readDoneCardIsEarlier() {
        assertEquals(DeckGroup.Earlier, groupOf(card("a", CardStatus.DONE, unread = false)))
    }
}
