package local.markhor.mobile.deck

import local.markhor.mobile.core.AskKind
import local.markhor.mobile.core.CardAsk
import local.markhor.mobile.core.CardStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DeckCardDetailTest {
    @Test
    fun askShowsReviewNeverAllow() {
        val ask = card("a", CardStatus.NEEDS_YOU).copy(ask = CardAsk(AskKind.APPROVAL, "Run a command", "a1", null))

        assertEquals(CardDetail("Run a command", DetailTone.Muted, review = true), cardDetail(ask))
    }

    @Test
    fun longFailReasonTakesItsOwnLine() {
        val long = card("a", CardStatus.FAILED).copy(failReason = "Agent error: the process exited with code 1")
        val short = card("b", CardStatus.FAILED).copy(failReason = "Timed out")

        assertTrue(reasonOwnsLine(cardDetail(long)!!))
        assertFalse(reasonOwnsLine(cardDetail(short)!!))
    }

    @Test
    fun plainCardHasNoDetail() {
        assertNull(cardDetail(card("a", CardStatus.IDLE)))
    }
}
