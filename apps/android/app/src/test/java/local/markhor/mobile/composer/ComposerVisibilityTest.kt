package local.markhor.mobile.composer

import local.markhor.mobile.core.CardStatus
import local.markhor.mobile.core.RunEndKind
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ComposerVisibilityTest {
    @Test
    fun expandsOnFocusTextOrStaged() {
        assertFalse(composerExpanded(false, "", 0))
        assertTrue(composerExpanded(true, "", 0))
        assertTrue(composerExpanded(false, "hi", 0))
        assertTrue(composerExpanded(false, "", 1))
    }

    @Test
    fun quickChipsOnlyWhenFocusedEmptyIdleAfterRun() {
        assertTrue(quickChipsVisible(true, "", 0, running = false, afterRun = true))
        assertFalse(quickChipsVisible(false, "", 0, false, true))
        assertFalse(quickChipsVisible(true, "x", 0, false, true))
        assertFalse(quickChipsVisible(true, "", 0, true, true))
        assertFalse(quickChipsVisible(true, "", 0, false, false))
    }

    @Test
    fun quickRepliesHideForAsksAndFailedRuns() {
        assertTrue(quickReplyOffered(RunEndKind.COMPLETED, CardStatus.DONE))
        assertTrue(quickReplyOffered(RunEndKind.STOPPED, CardStatus.STOPPED))
        assertFalse(quickReplyOffered(RunEndKind.FAILED, CardStatus.IDLE))
        assertFalse(quickReplyOffered(RunEndKind.COMPLETED, CardStatus.NEEDS_YOU))
        assertFalse(quickReplyOffered(null, CardStatus.DONE))
    }

    @Test
    fun stopOnlyWhileRunningWithNothingToSend() {
        assertTrue(showsStop(true, false, "r"))
        assertFalse(showsStop(true, true, "r"))
        assertFalse(showsStop(false, false, "r"))
        assertFalse(showsStop(true, false, null))
    }
}
