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
    fun dispatchUnknownOffersMarkDoneAndCancel() {
        assertEquals(listOf(SendResolution.MARK_DONE, SendResolution.CANCEL), rowResolutions(SendState.DISPATCH_UNKNOWN))
    }

    @Test
    fun settledStatesOfferNothing() {
        assertEquals(emptyList<SendResolution>(), rowResolutions(SendState.SENT))
    }
}
