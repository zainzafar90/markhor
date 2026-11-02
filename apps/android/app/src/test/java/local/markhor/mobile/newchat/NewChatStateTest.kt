package local.markhor.mobile.newchat

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.servers.ServerBinding
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class NewChatStateTest {
    private val binding = ServerBinding("mac", "ticket")

    @Test
    fun noAgentsYetStillOpensTheForm() {
        val state = NewChatState()

        state.loaded(emptyList(), binding, emptyList())

        assertTrue(state.load is NewChatLoad.Ready)
        assertFalse(state.canStart)
    }

    @Test
    fun lateAgentsPickTheDefault() {
        val state = NewChatState()

        state.loaded(emptyList(), binding, emptyList())
        state.offerAgents(listOf(AgentOption(AgentKind.CLAUDE, true)))

        assertEquals(AgentKind.CLAUDE, state.agent)
    }
}
