package local.markhor.mobile.newchat

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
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
}
