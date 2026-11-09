package local.markhor.mobile.newchat

import local.markhor.mobile.core.AcpAgentOption
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.servers.ServerBinding
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class NewChatAcpTest {
    private val binding = ServerBinding("mac", "ticket")
    private val devin = AcpAgentOption("devin", "Devin")
    private val hermes = AcpAgentOption("hermes", "Hermes")

    @Test
    fun aServerWithOnlyAcpAgentsStartsOnTheFirst() {
        val state = NewChatState()

        state.loaded(emptyList(), binding, emptyList(), listOf(devin, hermes))
        state.text = "hi"

        assertEquals(AgentKind.ACP, state.agent)
        assertEquals("Devin", state.agentTitle)
        assertTrue(state.canStart)
        assertEquals("devin", state.input()?.acpAgent)
    }

    @Test
    fun aNativeDefaultWinsAndCarriesNoAcpAgent() {
        val state = NewChatState()

        state.loaded(emptyList(), binding, listOf(AgentOption(AgentKind.CLAUDE, true)), listOf(devin))

        assertEquals(AgentKind.CLAUDE, state.agent)
        assertNull(state.acpAgent)
        assertEquals(2, state.agentChoices)
    }

    @Test
    fun pickingAnAcpAgentThenANativeOneDropsTheAcpName() {
        val state = NewChatState()

        state.loaded(emptyList(), binding, listOf(AgentOption(AgentKind.CLAUDE, true)), listOf(devin, hermes))
        state.pickAcp("hermes")
        assertEquals("Hermes", state.agentTitle)
        assertEquals("hermes", state.acpAgent)

        state.pickAgent(AgentKind.CLAUDE)
        assertNull(state.acpAgent)
    }

    @Test
    fun lateAcpAgentsStillOpenTheForm() {
        val state = NewChatState()

        state.loaded(emptyList(), binding, emptyList())
        assertEquals(0, state.agentChoices)

        state.offerAgents(emptyList(), listOf(devin))

        assertEquals(AgentKind.ACP, state.agent)
    }
}
