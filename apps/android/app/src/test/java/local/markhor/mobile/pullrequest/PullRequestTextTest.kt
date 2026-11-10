package local.markhor.mobile.pullrequest

import local.markhor.mobile.core.PullRequestChecks
import local.markhor.mobile.core.PullRequestDetail
import local.markhor.mobile.core.PullRequestReview
import local.markhor.mobile.core.PullRequestRow
import local.markhor.mobile.core.PullRequestStackPlace
import local.markhor.mobile.core.PullRequestState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PullRequestTextTest {
    private fun row(author: String, checks: PullRequestChecks?) =
        PullRequestRow(12uL, "https://github.com/a/b/pull/12", "Fix", author, PullRequestState.DRAFT, checks, null)

    @Test
    fun stackNamesTheOrder() {
        assertEquals("Stack 2 of 3", stackText(PullRequestStackPlace(2u, 3u)))
        assertNull(stackText(null))
    }

    @Test
    fun factsLeaveOutWhatIsUnknown() {
        val detail = PullRequestDetail(12uL, "", "Fix", "sam", PullRequestState.OPEN, "fix", "main", "abc123", null, PullRequestReview.APPROVED, emptyList())

        assertEquals(listOf("State", "Author", "Branches", "Review"), factsOf(detail).map { it.first })
    }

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
