package local.markhor.mobile.app

import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.servers.ChatRef
import org.junit.Assert.assertEquals
import org.junit.Test

class MarkhorRouteTest {
    @Test
    fun unpairedReturnsToPair() {
        assertEquals(Route.Pair, routeFor(ConnectionState.UNPAIRED, false))
        assertEquals(Route.Pair, routeFor(ConnectionState.CONNECTED, true))
    }

    @Test
    fun pairedShowsTheInboxEvenOffline() {
        assertEquals(Route.Deck, routeFor(ConnectionState.OFFLINE, false))
        assertEquals(Route.Blank, routeFor(ConnectionState.CONNECTING, false))
    }

    @Test
    fun sheetsSurviveEncoding() {
        listOf(Sheet.Usage, Sheet.Settings, Sheet.AddServer, Sheet.Approval(ChatRef("s1", "x:1")), Sheet.Question(ChatRef("s2", "y")), Sheet.Peek(ChatRef("s1", "z"))).forEach {
            assertEquals(it, decodeSheet(it.encode()))
        }

        assertEquals(Sheet.None, decodeSheet("approval:"))
        assertEquals(Sheet.None, decodeSheet("approval:no-server"))
    }
}
