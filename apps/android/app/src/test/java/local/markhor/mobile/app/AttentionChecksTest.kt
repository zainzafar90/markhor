package local.markhor.mobile.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AttentionChecksTest {
    @Test
    fun oneAnsweringServerMakesTheRunASuccess() {
        assertEquals(WorkOutcome.Success, workOutcome(listOf(CheckOutcome.Failed, CheckOutcome.Done)))
        assertEquals(WorkOutcome.Success, workOutcome(listOf(CheckOutcome.Offline, CheckOutcome.Done)))
    }

    @Test
    fun noAnswerAndAnOfflineServerRetries() {
        assertEquals(WorkOutcome.Retry, workOutcome(listOf(CheckOutcome.Failed, CheckOutcome.Offline)))
    }

    @Test
    fun noAnswerAndNoOfflineServerFails() {
        assertEquals(WorkOutcome.Failure, workOutcome(listOf(CheckOutcome.Failed)))
        assertEquals(WorkOutcome.Failure, workOutcome(emptyList()))
    }

    @Test
    fun anUnreadableServerLeavesThePairingsUnknown() {
        assertNull(knownPairings(listOf("a", null)))
    }

    @Test
    fun noServersAreKnownToBeNone() {
        assertEquals(emptySet<String>(), knownPairings(emptyList()))
    }
}
