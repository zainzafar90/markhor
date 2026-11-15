package local.markhor.mobile.chat

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ChatBackgroundLineTest {
    @Test
    fun tasksAndWakeupShareOneLine() {
        assertEquals("2 running tasks · Wakes in 5 min", backgroundLineText(2, "Wakes in 5 min"))
    }

    @Test
    fun oneTaskIsSingular() {
        assertEquals("1 running task", backgroundLineText(1, null))
    }

    @Test
    fun wakeupAloneStands() {
        assertEquals("Wakes in 5 min", backgroundLineText(0, "Wakes in 5 min"))
    }

    @Test
    fun nothingRunningHasNoLine() {
        assertNull(backgroundLineText(0, null))
    }

    @Test
    fun dotsPulseFromDimToFull() {
        assertEquals(1f, dotAlpha(0.25f, 0), 0.001f)
        assertEquals(0.3f, dotAlpha(0.75f, 0), 0.001f)
    }
}
