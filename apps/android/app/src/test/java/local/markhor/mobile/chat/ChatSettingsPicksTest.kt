package local.markhor.mobile.chat

import local.markhor.mobile.core.AcpAgentOption
import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.PermissionKind
import org.junit.Assert.assertEquals
import org.junit.Test

class ChatSettingsPicksTest {
    private fun view(agent: AgentKind, acp: String?) = ChatSettingsView(agent, acp, "default", "Default", "default", PermissionKind.ASK, emptyList(), false, null, null, 1uL, true)
    private val installed = listOf(AcpAgentOption("gemini", "Gemini"), AcpAgentOption("goose", "Goose"))
    private val builtIn = listOf(AgentKind.CLAUDE, AgentKind.CODEX)

    @Test
    fun installedAcpAgentsFollowTheBuiltInOnes() {
        val rows = pickRows(builtIn, installed, view(AgentKind.CLAUDE, null))

        assertEquals(listOf("Claude", "Codex", "Gemini", "Goose"), rows.map { it.label })
        assertEquals(listOf(null, null, "gemini", "goose"), rows.map { it.acp })
    }

    @Test
    fun anAcpChatNotInTheListStillShowsItself() {
        val rows = pickRows(builtIn, installed, view(AgentKind.ACP, "zed"))

        assertEquals("zed", rows.first().label)
        assertEquals(currentPick(view(AgentKind.ACP, "zed")), rows.first())
    }

    @Test
    fun anInstalledCurrentAcpAgentIsListedOnce() {
        val rows = pickRows(builtIn, installed, view(AgentKind.ACP, "gemini"))

        assertEquals(1, rows.count { it.acp == "gemini" })
        assertEquals(4, rows.size)
    }

    @Test
    fun noInstalledAcpAgentsChangesNothing() {
        assertEquals(listOf(AgentPick(AgentKind.CLAUDE), AgentPick(AgentKind.CODEX)), pickRows(builtIn, emptyList(), view(AgentKind.CLAUDE, null)))
    }
}
