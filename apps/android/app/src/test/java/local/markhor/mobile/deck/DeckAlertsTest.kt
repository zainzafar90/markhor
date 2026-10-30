package local.markhor.mobile.deck

import local.markhor.mobile.core.CardStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DeckAlertsTest {
    @Test
    fun sameAskDoesNotBuzzTwice() {
        val cards = listOf(card("a", CardStatus.NEEDS_YOU, waiting = 5L))
        val seen = askKeys(cards)

        assertTrue(freshAsks(seen, cards).isEmpty())
    }

    @Test
    fun newAskIsFresh() {
        val seen = askKeys(listOf(card("a", CardStatus.NEEDS_YOU, waiting = 5L)))
        val cards = listOf(card("a", CardStatus.NEEDS_YOU, waiting = 5L), card("b", CardStatus.NEEDS_YOU, waiting = 9L))

        assertEquals(setOf("b:9"), freshAsks(seen, cards))
    }
}
