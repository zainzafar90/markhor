package local.markhor.mobile.pullrequest

import local.markhor.mobile.core.PullRequestRow
import local.markhor.mobile.core.PullRequestState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PullRequestPagingTest {
    private fun row(number: ULong, title: String) =
        PullRequestRow(number, "https://github.com/a/b/pull/$number", title, "sam", PullRequestState.OPEN, null, null)

    @Test
    fun overlapKeepsNewerRowOnce() {
        val merged = mergePages(listOf(row(3uL, "old"), row(2uL, "old")), listOf(row(2uL, "new"), row(1uL, "new")))

        assertEquals(listOf(3uL, 2uL, 1uL), merged.map { it.number })
        assertEquals(listOf("old", "new", "new"), merged.map { it.title })
    }

    @Test
    fun refreshBlocksLoadMore() {
        assertTrue(canLoadMore(refreshing = false, loadingMore = false))
        assertFalse(canLoadMore(refreshing = true, loadingMore = false))
        assertFalse(canLoadMore(refreshing = false, loadingMore = true))
    }
}
