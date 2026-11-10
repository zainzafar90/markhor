package local.markhor.mobile.pullrequest

import local.markhor.mobile.core.PullRequestChecks
import local.markhor.mobile.core.PullRequestRow
import local.markhor.mobile.core.PullRequestState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PullRequestTextTest {
    private fun row(author: String, checks: PullRequestChecks?) =
        PullRequestRow(12uL, "https://github.com/a/b/pull/12", "Fix", author, PullRequestState.DRAFT, checks)

    @Test
    fun statesReadInPlainWords() {
        assertEquals("Draft", stateText(PullRequestState.DRAFT))
        assertEquals("Merged", stateText(PullRequestState.MERGED))
    }

    @Test
    fun noChecksShowNothing() {
        assertNull(checksText(null))
        assertEquals("Checks failing", checksText(PullRequestChecks.FAILING))
    }

    @Test
    fun theDetailJoinsAuthorStateAndChecks() {
        assertEquals("#12 by sam · Draft · Checks running", detailText(row("sam", PullRequestChecks.PENDING)))
        assertEquals("#12 · Draft", detailText(row("", null)))
    }
}
