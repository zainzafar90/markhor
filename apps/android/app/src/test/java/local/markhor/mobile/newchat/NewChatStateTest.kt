package local.markhor.mobile.newchat

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AcpAgentOption
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.core.BranchList
import local.markhor.mobile.core.BranchOption
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.servers.ChatRef
import local.markhor.mobile.servers.ServerBinding
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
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

    @Test
    fun aDraftWhoseServerIsGoneStaysUnsendableUntilAServerIsPicked() {
        val state = NewChatState()

        state.loaded(emptyList(), binding, listOf(AgentOption(AgentKind.CLAUDE, true)))
        state.keepDraft(StartInput("gone", "p1", AgentKind.CLAUDE, "fix the build"))

        assertEquals("fix the build", state.text)
        assertFalse(state.canStart)

        state.choose("p2")

        assertTrue(state.canStart)
    }

    @Test
    fun aCreatedChatWithoutANoteOpensAtOnce() {
        val chat = ChatRef("mac", "c1")

        assertEquals(chat, NewChatState().created(chat, null))
    }

    @Test
    fun aFetchNoteHoldsTheChatUntilTheNoteIsRead() {
        val state = NewChatState()
        val chat = ChatRef("mac", "c1")

        assertNull(state.created(chat, "fetch failed"))
        assertEquals("fetch failed", state.baseNote?.text)
        assertEquals(chat, state.openNoted())
        assertNull(state.baseNote)
    }

    @Test
    fun aRestoredChoiceKeepsItsModelAndBranchOnceTheListsArrive() {
        val state = NewChatState()
        val models = listOf(ModelOption("m1", "Fast", true, emptyList(), null), ModelOption("m2", "Deep", false, emptyList(), null))
        val branches = BranchList("main", "main", listOf(BranchOption("main", false, true, true), BranchOption("topic", false, false, false)))

        state.loaded(emptyList(), binding, emptyList(), listOf(AcpAgentOption("gem", "Gemini")))
        state.restore(StartInput("mac", null, AgentKind.ACP, "hi", "m2", "topic", "gem"))
        state.picks.resetModels(emptyList(), state.modelsScope)
        state.picks.resetBranches(state.branchesScope)
        state.picks.modelsFound(models)
        state.picks.branchesFound(branches)

        assertEquals("m2", state.picks.modelId)
        assertEquals("topic", state.picks.branch)
        assertEquals("gem", state.acpAgent)
    }

    @Test
    fun aResumedStartCarriesItsAcpAgentModelAndBase() {
        val starter = NewChatStarter(kotlinx.coroutines.CoroutineScope(kotlinx.coroutines.Dispatchers.Unconfined)) {}
        val saved = local.markhor.mobile.core.ResumedNewChat("c", "hi", "p", AgentKind.ACP, emptyList(), "gem", "m2", "topic")

        resumeStart(starter, saved, "s") { kotlinx.coroutines.CompletableDeferred<Result<String>>().await() }

        assertEquals(StartInput("s", "p", AgentKind.ACP, "hi", "m2", "topic", "gem"), starter.phase.value.input)
    }
}
