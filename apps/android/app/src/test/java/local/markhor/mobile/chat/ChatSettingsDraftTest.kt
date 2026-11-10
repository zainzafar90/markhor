package local.markhor.mobile.chat

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.ChatSettingsView
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.core.OptionField
import local.markhor.mobile.core.OptionToggle
import local.markhor.mobile.core.PermissionKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatSettingsDraftTest {
    private val view = ChatSettingsView(AgentKind.CLAUDE, null, "default", "Opus", "default", PermissionKind.ASK, emptyList(), false, null, null, 1uL, true)

    @Test
    fun unchangedDraftSendsNothing() {
        assertNull(changeOf(view, draftOf(view)))
    }

    @Test
    fun onlyChangedFieldsGo() {
        val change = changeOf(view, draftOf(view).copy(model = "opus", plan = true))

        assertEquals("opus", change?.model)
        assertEquals(true, change?.plan)
        assertNull(change?.effort)
        assertNull(change?.permission)
    }

    @Test
    fun defaultModelIsSelectedWhenSettingIsDefaultWord() {
        val option = ModelOption("opus-5", "Opus", true, emptyList(), null)

        assertTrue(isSelected(option, "default"))
        assertTrue(isSelected(option, ""))
        assertFalse(isSelected(ModelOption("x", "X", false, emptyList(), null), "default"))
    }

    @Test
    fun searchFiltersByLabel() {
        val models = listOf(ModelOption("a", "Claude Opus", false, emptyList(), null), ModelOption("b", "Haiku", false, emptyList(), null))

        assertEquals(listOf("b"), visibleModels(models, " hai ").map { it.id })
        assertEquals(2, visibleModels(models, "").size)
    }

    private fun option(id: String) = ModelOption(id, id, false, emptyList(), null)

    @Test
    fun twoProvidersMakeTwoTitledGroups() {
        val groups = groupModels(listOf(option("anthropic/a"), option("openai/b"), option("anthropic/c")))

        assertEquals(listOf("Anthropic", "Openai"), groups.map { it.title })
        assertEquals(2, groups[0].models.size)
    }

    @Test
    fun oneProviderOrNoneStaysOneUntitledGroup() {
        assertNull(groupModels(listOf(option("anthropic/a"), option("anthropic/c"))).single().title)
        assertNull(groupModels(listOf(option("a"), option("b"))).single().title)
    }

    @Test
    fun agentPanelShowsForTwoAgentsAndAcpCanLeave() {
        val two = listOf(AgentKind.CLAUDE, AgentKind.CODEX)

        assertTrue(showsAgents(agentChoices(two, AgentKind.CLAUDE)))
        assertFalse(showsAgents(agentChoices(listOf(AgentKind.CLAUDE), AgentKind.CLAUDE)))
        assertEquals(listOf(AgentKind.ACP, AgentKind.CLAUDE), agentChoices(listOf(AgentKind.CLAUDE), AgentKind.ACP))
        assertTrue(showsAgents(agentChoices(listOf(AgentKind.CLAUDE), AgentKind.ACP)))
    }

    @Test
    fun agentChangeIsBlockedOfflineOrBusy() {
        assertEquals(WaitForTurn, agentBlockReason(TurnFacts(offline = false, busy = true)))
        assertEquals("This server is offline.", agentBlockReason(TurnFacts(offline = true, busy = true)))
        assertNull(agentBlockReason(TurnFacts(offline = false, busy = false)))
    }

    @Test
    fun switchKeepsOnlyARealModel() {
        assertNull(switchModel("default"))
        assertNull(switchModel(""))
        assertEquals("opus", switchModel("opus"))
    }

    private val fast = OptionToggle(OptionField.FAST_MODE, "Fast mode", false)

    @Test
    fun aFlippedToggleSendsOnlyItsField() {
        val change = optionsChangeOf(view, listOf(fast), draftOf(view).copy(picked = mapOf(OptionField.FAST_MODE to true)))

        assertEquals(true, change?.fastMode)
        assertNull(change?.thinking)
    }

    @Test
    fun aToggleFlippedBackSendsNothing() {
        val draft = draftOf(view).copy(picked = mapOf(OptionField.FAST_MODE to false))

        assertNull(optionsChangeOf(view, listOf(fast), draft))
        assertNull(optionsChangeOf(view, emptyList(), draftOf(view).copy(picked = mapOf(OptionField.FAST_MODE to true))))
    }
}
