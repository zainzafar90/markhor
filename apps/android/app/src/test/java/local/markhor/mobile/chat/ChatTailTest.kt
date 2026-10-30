package local.markhor.mobile.chat

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatTailTest {
    @Test
    fun followsWhenAtTailAndGrown() {
        assertEquals(TailMove.Follow, tailMove(following = true, grew = true))
    }

    @Test
    fun pillWhenScrolledUp() {
        assertEquals(TailMove.Pill, tailMove(following = false, grew = true))
    }

    @Test
    fun staysWhenNothingGrew() {
        assertEquals(TailMove.Stay, tailMove(following = true, grew = false))
    }

    @Test
    fun tailMeansNewestItemAtBottom() {
        assertTrue(atTail(0, 10))
        assertFalse(atTail(0, 400))
        assertFalse(atTail(2, 0))
    }

    @Test
    fun loadsOlderNearTheTopOnlyWhenIdle() {
        assertTrue(shouldLoadOlder(lastVisible = 95, total = 100, hasOlder = true, loading = false))
        assertFalse(shouldLoadOlder(50, 100, true, false))
        assertFalse(shouldLoadOlder(95, 100, false, false))
        assertFalse(shouldLoadOlder(95, 100, true, true))
        assertFalse(shouldLoadOlder(0, 0, true, false))
    }
}
