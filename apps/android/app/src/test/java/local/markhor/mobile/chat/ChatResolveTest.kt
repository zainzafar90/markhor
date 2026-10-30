package local.markhor.mobile.chat

import local.markhor.mobile.core.SendResolution
import local.markhor.mobile.core.SendState
import org.junit.Assert.assertEquals
import org.junit.Test

class ChatResolveTest {
    @Test
    fun anUnacknowledgedSendOffersStopWhileSendingAndRetryOrDiscardOnceHeld() {
        assertEquals(listOf(SendResolution.STOP), rowResolutions(SendState.SENDING))
        assertEquals(listOf(SendResolution.RETRY, SendResolution.DISCARD), rowResolutions(SendState.UNCONFIRMED))
    }

    @Test
    fun aFailedRunOffersRetryOnly() {
        assertEquals(listOf(SendResolution.RETRY), rowResolutions(SendState.FAILED))
    }

    @Test
    fun anInterruptedRunOffersRetryAndAReplacedOriginOffersNoSendAgain() {
        assertEquals(listOf(SendResolution.RETRY), rowResolutions(SendState.INTERRUPTED))
        assertEquals(listOf(SendResolution.MARK_DONE, SendResolution.CANCEL), rowResolutions(SendState.UNKNOWN_REPLACED))
        assertEquals("Run interrupted", sendStateWord(SendState.INTERRUPTED)?.first)
    }

    @Test
    fun dispatchUnknownOffersMarkDoneSendAgainAndCancel() {
        val expected = listOf(SendResolution.MARK_DONE, SendResolution.SEND_AS_NEW, SendResolution.CANCEL)

        assertEquals(expected, rowResolutions(SendState.DISPATCH_UNKNOWN))
    }

    @Test
    fun settledAndCheckingStatesOfferNothing() {
        assertEquals(emptyList<SendResolution>(), rowResolutions(SendState.SENT))
        assertEquals(emptyList<SendResolution>(), rowResolutions(SendState.CANCELLED))
        assertEquals(emptyList<SendResolution>(), rowResolutions(SendState.CHECKING))
    }

    @Test
    fun theWordsMatchTheStates() {
        assertEquals("Not confirmed", sendStateWord(SendState.UNCONFIRMED)?.first)
        assertEquals("Run failed", sendStateWord(SendState.FAILED)?.first)
        assertEquals("Checking…", sendStateWord(SendState.CHECKING)?.first)
        assertEquals("May have run", sendStateWord(SendState.DISPATCH_UNKNOWN)?.first)
        assertEquals("Cancelled", sendStateWord(SendState.CANCELLED)?.first)
    }
}
