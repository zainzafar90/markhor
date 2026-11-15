package local.markhor.mobile.chat

import local.markhor.mobile.core.WaitState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ChatWaitClockTest {
    @Test
    fun nothingWaitingSaysNothing() {
        assertNull(ChatWaitClock(0).phrase(5_000))
    }

    @Test
    fun queuedIsItsOwnPhrase() {
        val clock = ChatWaitClock(0)

        clock.observe(WaitState.Queued, 0)

        assertEquals(WaitPhrase.Queued, clock.phrase(1_000))
    }

    @Test
    fun wordTimeRestartsOnANewTurnOnly() {
        val clock = ChatWaitClock(0)

        clock.observe(WaitState.Word("a"), 1_000)
        clock.observe(WaitState.Word("a"), 4_000)

        assertEquals(WaitPhrase.Word("a", 4_000), clock.phrase(5_000))

        clock.observe(WaitState.Word("b"), 6_000)

        assertEquals(WaitPhrase.Word("b", 500), clock.phrase(6_500))
    }

    @Test
    fun thinkingIdlesWhenTheThoughtStopsGrowing() {
        val clock = ChatWaitClock(0)

        clock.observe(WaitState.Thinking("a", 10uL), 1_000)
        clock.observe(WaitState.Thinking("a", 20uL), 3_000)

        assertEquals(WaitPhrase.Thinking(elapsedS = 5, thoughtS = 2, idleMs = 3_000), clock.phrase(6_000))
    }

    @Test
    fun compactingCountsFromItsOwnStart() {
        val clock = ChatWaitClock(0)

        clock.observe(WaitState.Word("a"), 0)
        clock.observe(WaitState.Compacting("a"), 4_000)
        clock.observe(WaitState.Compacting("a"), 5_000)

        assertEquals(WaitPhrase.Compacting(3), clock.phrase(7_900))
    }

    @Test
    fun endingTheTurnClearsTheLine() {
        val clock = ChatWaitClock(0)

        clock.observe(WaitState.Word("a"), 0)
        clock.observe(WaitState.None, 1_000)

        assertNull(clock.phrase(2_000))
    }
}
