package local.markhor.mobile.app

import local.markhor.mobile.core.ConnectionState
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MarkhorUnpairNoticeTest {
    @Test
    fun savedPairingRejectedOnColdStartShowsNotice() {
        assertTrue(showUnpairedNotice(ConnectionState.UNPAIRED, hadPairing = true, leftByChoice = false))
    }

    @Test
    fun firstLaunchShowsNoNotice() {
        assertFalse(showUnpairedNotice(ConnectionState.UNPAIRED, hadPairing = false, leftByChoice = false))
    }

    @Test
    fun leavingByChoiceShowsNoNotice() {
        assertFalse(showUnpairedNotice(ConnectionState.UNPAIRED, hadPairing = true, leftByChoice = true))
    }

    @Test
    fun otherStatesNeverShowIt() {
        assertFalse(showUnpairedNotice(ConnectionState.OFFLINE, hadPairing = true, leftByChoice = false))
    }
}
