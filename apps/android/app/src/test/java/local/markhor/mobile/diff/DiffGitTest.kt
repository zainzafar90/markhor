package local.markhor.mobile.diff

import local.markhor.mobile.core.GitOutcome
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DiffGitTest {
    @Test
    fun blankMessageCannotCommit() {
        assertFalse(canCommit("  \n", busy = false))
    }

    @Test
    fun busyCannotCommit() {
        assertFalse(canCommit("fix", busy = true))
    }

    @Test
    fun typedMessageCanCommit() {
        assertTrue(canCommit("fix", busy = false))
    }

    @Test
    fun needsConfirmBecomesAQuestionForBothSteps() {
        val outcome = GitOutcome.NeedsConfirm("main is the default branch.")
        val ask = GitResult.Ask("main is the default branch.")

        assertEquals(ask, gitResult(outcome, GitStep.Push))
        assertEquals(ask, gitResult(outcome, GitStep.Commit("x")))
    }

    @Test
    fun doneAndNothingReadPerStep() {
        assertEquals(GitResult.Notice("Committed."), gitResult(GitOutcome.Done, GitStep.Commit("x")))
        assertEquals(GitResult.Notice("Nothing to push."), gitResult(GitOutcome.Nothing, GitStep.Push))
    }
}
