package local.markhor.mobile.servers

import local.markhor.mobile.core.ConnectionState
import org.junit.Assert.assertEquals
import org.junit.Test

class ServerStatusWordTest {
    @Test
    fun everyStateHasItsOwnWord() {
        val words = ConnectionState.entries.map { statusWord(it) }

        assertEquals(ConnectionState.entries.size, words.toSet().size)
        assertEquals("Connected", statusWord(ConnectionState.CONNECTED))
        assertEquals("Offline", statusWord(ConnectionState.OFFLINE))
        assertEquals("Paused", statusWord(ConnectionState.SUSPENDED))
        assertEquals("Not paired", statusWord(ConnectionState.UNPAIRED))
    }

    @Test
    fun theToneFollowsTheConnection() {
        assertEquals(StatusTone.Good, statusTone(ConnectionState.CONNECTED))
        assertEquals(StatusTone.Warn, statusTone(ConnectionState.CONNECTING))
        assertEquals(StatusTone.Warn, statusTone(ConnectionState.RECONNECTING))
        assertEquals(StatusTone.Bad, statusTone(ConnectionState.OFFLINE))
        assertEquals(StatusTone.Quiet, statusTone(ConnectionState.SUSPENDED))
        assertEquals(StatusTone.Quiet, statusTone(ConnectionState.UNPAIRED))
    }
}
