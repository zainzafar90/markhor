package local.markhor.mobile.diff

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
}
