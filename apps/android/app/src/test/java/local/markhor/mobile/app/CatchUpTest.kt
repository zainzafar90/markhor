package local.markhor.mobile.app

import org.junit.Test
import kotlinx.coroutines.flow.MutableStateFlow
import local.markhor.mobile.core.AwayReason
import local.markhor.mobile.core.AwayStop
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue

class CatchUpTest {
    private val stops = listOf(AwayStop("a", "", AwayReason.ASKED), AwayStop("b", "", AwayReason.FAILED), AwayStop("c", "", AwayReason.FINISHED))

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
        val target = MutableStateFlow<String?>(null)
        val catchUp = CatchUp(target) { }

        catchUp.start(stops)
        assertEquals("a", target.value)
        catchUp.next()
        assertEquals("b", target.value)
        assertEquals("2 of 3", catchUp.walk.value?.position)
    }

    @Test
    fun finishingClearsTheWalkAndTheRow() {
        val target = MutableStateFlow<String?>(null)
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
}
