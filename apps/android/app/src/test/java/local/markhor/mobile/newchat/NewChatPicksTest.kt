package local.markhor.mobile.newchat

import local.markhor.mobile.core.AgentKind
import local.markhor.mobile.core.AgentOption
import local.markhor.mobile.core.BranchList
import local.markhor.mobile.core.BranchOption
import local.markhor.mobile.core.ModelOption
import local.markhor.mobile.servers.ServerBinding
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class NewChatPicksTest {
    private val fast = ModelOption("m1", "Fast", true, emptyList(), null)
    private val deep = ModelOption("m2", "Deep", false, emptyList(), null)
    private val main = BranchOption("main", false, true, true)
    private val topic = BranchOption("topic", false, false, false)
    private val remote = BranchOption("origin/topic", true, false, false)

    @Test
    fun aLoneDefaultModelOffersNoMenuButALoneOtherDoes() {
        assertFalse(offersModels(listOf(fast)))
        assertTrue(offersModels(listOf(deep)))
        assertTrue(offersModels(listOf(fast, deep)))
        assertEquals("Fast", modelTitle(listOf(fast, deep), null))
        assertEquals("Deep", modelTitle(listOf(fast, deep), "m2"))
    }

    @Test
    fun pickingTheDefaultModelKeepsTheServersChoice() {
        val picks = NewChatPicks()

        picks.resetModels(listOf(fast, deep))
        picks.pick(deep)
        assertEquals("m2", picks.modelId)

        picks.pick(fast)
        assertNull(picks.modelId)
    }

    @Test
    fun aVanishedModelPickFallsBackToDefault() {
        val picks = NewChatPicks()

        picks.resetModels(listOf(fast, deep))
        picks.pick(deep)
        picks.modelsFound(listOf(fast))

        assertNull(picks.modelId)
    }

    @Test
    fun branchesOfferAMenuOnlyBesidesTheStartingOne() {
        assertFalse(offersBranches(null))
        assertFalse(offersBranches(BranchList("main", "main", listOf(main))))
        assertTrue(offersBranches(BranchList("main", "main", listOf(main, topic))))
    }

    @Test
    fun aLocalBranchHidesItsRemoteTwin() {
        val twin = BranchOption("topic", true, false, false)

        assertEquals(listOf(topic), menuBranches(listOf(topic, twin)))
        assertEquals(listOf(remote), menuBranches(listOf(remote)))
    }

    @Test
    fun theStartingBranchIsNotSentAsAChoice() {
        val picks = NewChatPicks()

        picks.branchesFound(BranchList("main", "main", listOf(main, topic)))
        picks.pick(topic)
        assertEquals("topic", picks.branch)
        assertEquals("topic", picks.branchTitle)

        picks.pick(main)
        assertNull(picks.branch)
        assertEquals("main", picks.branchTitle)
    }

    @Test
    fun aRecoveredChoiceWaitsForTheRestoredScopesLists() {
        val picks = NewChatPicks()

        picks.resetModels(listOf(fast, deep), "other")
        picks.branchesFound(BranchList("main", "main", listOf(main, topic)))
        picks.recover("m2", "topic", "mine", "mine")
        assertNull(picks.modelId)

        picks.resetModels(emptyList(), "mine")
        picks.resetBranches("mine")
        picks.modelsFound(listOf(fast, deep))
        picks.branchesFound(BranchList("main", "main", listOf(main, topic)))

        assertEquals("m2", picks.modelId)
        assertEquals("topic", picks.branch)
    }

    @Test
    fun theStartInputCarriesTheModelAndBranch() {
        val state = NewChatState()

        state.loaded(emptyList(), ServerBinding("mac", "t"), listOf(AgentOption(AgentKind.CLAUDE, true)))
        state.picks.resetModels(listOf(fast, deep))
        state.picks.pick(deep)
        state.picks.branchesFound(BranchList("main", "main", listOf(main, topic)))
        state.picks.pick(topic)
        state.text = "go"

        val input = state.input()

        assertEquals("m2", input?.model)
        assertEquals("topic", input?.base)
    }
}
