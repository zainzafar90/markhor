package local.markhor.mobile.diff

import local.markhor.mobile.core.GitOutcome
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DiffBranchTest {
    @Test
    fun blankNameOrBusyCannotCreate() {
        assertFalse(canCreateBranch(" ", busy = false))
        assertFalse(canCreateBranch("feat/x", busy = true))
        assertTrue(canCreateBranch("feat/x", busy = false))
    }

    @Test
    fun noticesReadPerStep() {
        assertEquals("Switched to dev.", branchNotice(GitOutcome.Done, BranchStep.Switch("dev")))
        assertEquals("Created dev.", branchNotice(GitOutcome.Done, BranchStep.Create("dev")))
        assertEquals("Already on dev.", branchNotice(GitOutcome.Nothing, BranchStep.Switch("dev")))
    }

    @Test
    fun fetchedBranchWinsOverTheDiffView() {
        assertEquals("dev", shownBranch("dev", "main"))
        assertEquals("main", shownBranch(null, "main"))
        assertEquals(null, shownBranch(null, null))
    }

    @Test
    fun searchTextIsTrimmedAndBlankMeansNone() {
        assertEquals(null, branchQuery(" \n"))
        assertEquals("feat", branchQuery(" feat "))
    }
}
