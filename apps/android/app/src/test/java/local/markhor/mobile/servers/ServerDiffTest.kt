package local.markhor.mobile.servers

import local.markhor.mobile.core.ConnectionState
import local.markhor.mobile.core.ServerSummary
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ServerDiffTest {
    private fun server(id: String) = ServerSummary(id, id.uppercase(), "$id.example.com", ConnectionState.CONNECTED)

    private fun view(vararg ids: String, tickets: Map<String, String> = ids.associateWith { "t-$it" }) =
        ServerView(ids.map(::server), ids.map { "p-$it" }.toSet(), tickets)

    @Test
    fun nothingChangedIsAnEmptyDiff() {
        val diff = diffServers(view("a", "b"), view("a", "b"))

        assertTrue(diff.gone.isEmpty())
        assertTrue(diff.voided.isEmpty())
        assertTrue(diff.lostPairings.isEmpty())
    }

    @Test
    fun aLostServerVoidsOnlyItsOwnChats() {
        val diff = diffServers(view("a", "b"), view("a"))

        assertEquals(listOf("B"), diff.gone.map { it.name })
        assertEquals(setOf("b"), diff.voided)
        assertEquals(setOf("p-b"), diff.lostPairings)
    }

    @Test
    fun aReplacedPairingVoidsItsChatsButKeepsTheServer() {
        val next = view("a", "b", tickets = mapOf("a" to "t-a", "b" to "t-new"))
        val diff = diffServers(view("a", "b"), next)

        assertTrue(diff.gone.isEmpty())
        assertEquals(setOf("b"), diff.voided)
    }

    @Test
    fun aNewServerChangesNothingOld() {
        val diff = diffServers(view("a"), view("a", "b"))

        assertTrue(diff.gone.isEmpty())
        assertTrue(diff.voided.isEmpty())
    }

    @Test
    fun losingTheLastServerListsItsPairing() {
        val diff = diffServers(view("a"), view())

        assertEquals(setOf("p-a"), diff.lostPairings)
        assertEquals(setOf("a"), diff.voided)
    }
}
