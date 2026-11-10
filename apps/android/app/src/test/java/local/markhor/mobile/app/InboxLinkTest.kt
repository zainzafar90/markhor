package local.markhor.mobile.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class InboxLinkTest {
    @Test
    fun onlyTheBareInboxLinkCounts() {
        assertTrue(isInboxLink("markhor://inbox"))
        assertFalse(isInboxLink("markhor://inbox/x"))
        assertFalse(isInboxLink("markhor://chat/abc"))
        assertFalse(isInboxLink(null))
    }

    @Test
    fun aRequestIsHandedOverOnce() {
        val requests = InboxRequests()

        requests.request()
        assertTrue(requests.pending.value)
        requests.take()
        assertFalse(requests.pending.value)
    }
}
