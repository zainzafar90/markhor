package local.markhor.mobile.app

import org.junit.Test
import local.markhor.mobile.servers.ChatRef
import kotlinx.coroutines.flow.MutableStateFlow
import local.markhor.mobile.core.AwayReason
import local.markhor.mobile.core.AwayStop
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue

class CatchUpTest {
    private val stops = listOf(AwayStop("a", "s1", AwayReason.ASKED), AwayStop("b", "s2", AwayReason.FAILED), AwayStop("c", "s1", AwayReason.FINISHED))

    @Test
    fun walkReadsPositionAndEnds() {
        var walk = AwayWalk(stops)

        assertEquals("1 of 3", walk.position)
        assertEquals("a", walk.current?.id)
        walk = walk.advance().advance()
        assertTrue(walk.isLast)
        assertEquals("3 of 3", walk.position)
    }

    @Test
    fun startOpensTheFirstStopAndNextMovesOn() {
        val target = MutableStateFlow<ChatRef?>(null)
        val catchUp = CatchUp(target) { }

        catchUp.start(stops)
        assertEquals(ChatRef("s1", "a"), target.value)
        catchUp.next()
        assertEquals(ChatRef("s2", "b"), target.value)
        assertEquals("2 of 3", catchUp.walk.value?.position)
    }

    @Test
    fun finishingClearsTheWalkAndTheRow() {
        val target = MutableStateFlow<ChatRef?>(null)
        var dismissed = 0
        val catchUp = CatchUp(target) { dismissed += 1 }

        catchUp.start(stops)
        repeat(3) { catchUp.next() }
        assertNull(catchUp.walk.value)
        assertEquals(1, dismissed)
    }

    @Test
    fun noStopsMeansNoWalk() {
        val catchUp = CatchUp(MutableStateFlow(null)) { }

        catchUp.start(emptyList())
        assertNull(catchUp.walk.value)
    }

    @Test
    fun aPairingChangeDropsTheWalkWithoutDismissing() {
        var dismissed = 0
        val catchUp = CatchUp(MutableStateFlow(null)) { dismissed += 1 }

        catchUp.start(stops)
        catchUp.reset()
        assertNull(catchUp.walk.value)
        assertEquals(0, dismissed)
    }

    @Test
    fun losingAServerDropsOnlyItsStops() {
        val catchUp = CatchUp(MutableStateFlow(null)) { }

        catchUp.start(stops)
        catchUp.forget("s1")
        assertEquals(listOf("b"), catchUp.walk.value?.stops?.map { it.id })
    }

    @Test
    fun losingTheServerOfTheCurrentStopOpensTheNextOne() {
        val target = MutableStateFlow<ChatRef?>(null)
        val catchUp = CatchUp(target) { }

        catchUp.start(stops)
        catchUp.forget("s1")
        assertEquals(ChatRef("s2", "b"), target.value)
    }

    @Test
    fun losingEveryServerEndsTheWalk() {
        val catchUp = CatchUp(MutableStateFlow(null)) { }

        catchUp.start(stops)
        catchUp.forget("s1")
        catchUp.forget("s2")
        assertNull(catchUp.walk.value)
    }
}
