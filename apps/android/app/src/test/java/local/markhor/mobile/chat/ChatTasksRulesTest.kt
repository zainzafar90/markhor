package local.markhor.mobile.chat

import local.markhor.mobile.core.TaskKind
import org.junit.Test
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull

class ChatTasksRulesTest {
    @Test
    fun `every listed task says nothing`() {
        assertNull(unlistedText(3, 3))
        assertNull(unlistedText(0, 2))
    }

    @Test
    fun `hidden tasks are counted`() {
        assertEquals("1 more task is not listed", unlistedText(21, 20))
        assertEquals("5 more tasks are not listed", unlistedText(25, 20))
    }

    @Test
    fun `kinds read as words`() {
        assertEquals("Command", kindWord(TaskKind.COMMAND))
        assertEquals("Agent", kindWord(TaskKind.AGENT))
    }
}
