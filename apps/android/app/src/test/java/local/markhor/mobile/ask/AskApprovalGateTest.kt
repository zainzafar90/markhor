package local.markhor.mobile.ask

import local.markhor.mobile.core.AllowBlock
import local.markhor.mobile.core.ConnectionState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AskApprovalGateTest {
    private val live = ConnectionState.CONNECTED

    @Test
    fun allowNeedsEveryCondition() {
        assertTrue(allowEnabled(true, null, true, live))
        assertFalse(allowEnabled(false, null, true, live))
        assertFalse(allowEnabled(true, null, false, live))
        assertFalse(allowEnabled(true, null, true, ConnectionState.RECONNECTING))
        assertFalse(allowEnabled(true, null, true, ConnectionState.OFFLINE))
    }

    @Test
    fun blockedNeverAllows() {
        assertFalse(allowEnabled(true, AllowBlock.TOO_LONG, true, live))
        assertFalse(allowEnabled(true, AllowBlock.NOT_LIVE, true, live))
    }

    @Test
    fun tooLongSaysToOpenTheMac() {
        assertEquals("Too long to check on the phone; open it on the Mac", blockedNotice(AllowBlock.TOO_LONG))
    }
}
