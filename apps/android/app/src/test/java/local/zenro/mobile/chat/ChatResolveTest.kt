package local.zenro.mobile.chat

import local.zenro.mobile.core.SendResolution
import local.zenro.mobile.core.SendState
import org.junit.Assert.assertEquals
import org.junit.Test

class ChatResolveTest {
    @Test
    fun failedAndUnconfirmedOfferRetryAndCancel() {
        val expected = listOf(SendResolution.RETRY, SendResolution.CANCEL)

        assertEquals(expected, rowResolutions(SendState.FAILED))
        assertEquals(expected, rowResolutions(SendState.UNCONFIRMED))
    }

    @Test
    fun dispatchUnknownOffersMarkDoneSendAgainAndCancel() {
        val expected = listOf(SendResolution.MARK_DONE, SendResolution.SEND_AS_NEW, SendResolution.CANCEL)

        assertEquals(expected, rowResolutions(SendState.DISPATCH_UNKNOWN))
    }

    @Test
    fun settledStatesOfferNothing() {
        assertEquals(emptyList<SendResolution>(), rowResolutions(SendState.SENT))
        assertEquals(emptyList<SendResolution>(), rowResolutions(SendState.CANCELLED))
        assertEquals(emptyList<SendResolution>(), rowResolutions(SendState.CANCELLED_UNKNOWN))
    }

    @Test
    fun aCancelledUnknownKeepsTheMayHaveRunWord() {
        assertEquals("Cancelled", sendStateWord(SendState.CANCELLED)?.first)
        assertEquals("Cancelled. May have run", sendStateWord(SendState.CANCELLED_UNKNOWN)?.first)
    }
}
