package local.markhor.mobile.pullrequest

import local.markhor.mobile.core.PullRequestState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PullRequestWriteRulesTest {
    @Test
    fun commentIsTrimmed() {
        assertEquals(CommentCheck.Ready("hi"), checkComment("  hi\n"))
    }

    @Test
    fun blankCommentIsRefused() {
        assertEquals(CommentCheck.Empty, checkComment(" \n\t"))
        assertEquals("Write a comment first.", commentProblem(CommentCheck.Empty))
    }

    @Test
    fun capCountsCharactersNotUnits() {
        assertTrue(checkComment("a".repeat(COMMENT_CAP)) is CommentCheck.Ready)
        assertEquals(CommentCheck.TooLong, checkComment("a".repeat(COMMENT_CAP + 1)))
        assertTrue(checkComment("😀".repeat(COMMENT_CAP)) is CommentCheck.Ready)
        assertNull(commentProblem(CommentCheck.Ready("x")))
    }

    @Test
    fun onlyOpenAndDraftTakeWrites() {
        assertTrue(canWrite(PullRequestState.OPEN))
        assertTrue(canWrite(PullRequestState.DRAFT))
        assertFalse(canWrite(PullRequestState.MERGED))
        assertFalse(canWrite(PullRequestState.CLOSED))
    }

    @Test
    fun buttonsLockWhileBusy() {
        assertFalse(buttonsEnabled(true))
        assertTrue(buttonsEnabled(false))
    }
}
