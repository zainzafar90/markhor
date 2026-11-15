package local.markhor.mobile.composer

import org.junit.Test
import org.junit.Assert.assertEquals

class ComposerHoldTest {
    private val done = Staged(1, "a.png", "id")
    private val going = Staged(2, "b.png", null)
    private val failed = Staged(3, "c.png", null, failed = true)

    @Test
    fun `waits while a file is still going up`() {
        assertEquals(HoldOutcome.Wait, holdOutcome(listOf(done, going), "hi"))
    }

    @Test
    fun `releases once every file is ready`() {
        assertEquals(HoldOutcome.Release, holdOutcome(listOf(done), "hi"))
        assertEquals(HoldOutcome.Release, holdOutcome(listOf(done), ""))
    }

    @Test
    fun `a failed file drops the hold`() {
        assertEquals(HoldOutcome.Drop, holdOutcome(listOf(done, failed, going), "hi"))
    }

    @Test
    fun `nothing left to send drops the hold`() {
        assertEquals(HoldOutcome.Drop, holdOutcome(emptyList(), " "))
    }
}
