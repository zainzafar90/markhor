package local.markhor.mobile.servers

import local.markhor.mobile.app.emptyInbox
import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.deck.bannerText
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ServerNoticeTextTest {
    private val quiet = emptyInbox().copy(connection = ConnectionState.CONNECTED)

    @Test
    fun oneOfflineServerIsNamed() {
        val inbox = quiet.copy(offlineServers = listOf("VPS"))

        assertEquals("VPS is offline. Its chats may be out of date.", bannerText(inbox, null))
    }

    @Test
    fun severalOfflineServersAreCounted() {
        val inbox = quiet.copy(offlineServers = listOf("VPS", "Mac"))

        assertEquals("2 servers are offline.", bannerText(inbox, null))
    }

    @Test
    fun aNoticeComesBeforeTheOfflineLine() {
        val inbox = quiet.copy(offlineServers = listOf("VPS"))

        assertEquals("VPS unpaired this phone.", bannerText(inbox, unpairedNotice("VPS")))
    }

    @Test
    fun noServersOfflineAndNoNoticeShowsNothing() {
        assertNull(bannerText(quiet, null))
    }

    @Test
    fun singleServerLinesStayAsToday() {
        assertEquals("Offline. Showing the last saved inbox.", bannerText(quiet.copy(connection = ConnectionState.OFFLINE), null))
        assertEquals("Reconnecting…", bannerText(quiet.copy(connection = ConnectionState.RECONNECTING), null))
    }

    @Test
    fun aMovedServerNamesItsNewHost() {
        assertEquals("VPS now uses vps2.example.com.", movedNotice("VPS", "vps2.example.com"))
    }

    @Test
    fun theProjectLineAddsTheServerOnlyWhenSet() {
        assertEquals("api · VPS", projectLine("api", "VPS"))
        assertEquals("api", projectLine("api", null))
        assertEquals("No project · VPS", projectLine(null, "VPS"))
        assertEquals("No project", projectLine(null, null))
    }
}
