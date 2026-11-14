package local.markhor.mobile.composer

import local.markhor.mobile.core.ComposerState
import local.markhor.mobile.core.SendMode
import local.markhor.mobile.core.SteerAvailability
import local.markhor.mobile.core.WaitState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ComposerRunIdTest {
    private fun state(running: Boolean, steer: SteerAvailability, stop: String?) = ComposerState(
        canSend = true, blockedReason = null, savedUnreadable = false, running = running, offline = false, defaultMode = SendMode.QUEUE,
        steer = steer, stopRunId = stop, stopping = false, queued = emptyList(), closing = null, wait = WaitState.None,
    )

    @Test
    fun queueUsesTheStopRun() {
        assertEquals("r1", expectedRunId(state(true, SteerAvailability.Hidden(null), "r1"), SendMode.QUEUE))
    }

    @Test
    fun steerUsesTheReadyRun() {
        assertEquals("r2", expectedRunId(state(true, SteerAvailability.Ready("r2"), "r1"), SendMode.STEER))
    }

    @Test
    fun idleSendsNoRunId() {
        assertNull(expectedRunId(state(false, SteerAvailability.Hidden(null), null), SendMode.QUEUE))
        assertNull(expectedRunId(null, SendMode.QUEUE))
    }
}
