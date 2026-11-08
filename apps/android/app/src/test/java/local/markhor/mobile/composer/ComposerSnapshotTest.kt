package local.markhor.mobile.composer

import org.junit.Assert.assertEquals
import org.junit.Test

class ComposerSnapshotTest {
    @Test
    fun onlyTheSubmittedTextIsRemovedAfterASend() {
        assertEquals("", unsentAfter("hello", "hello"))
        assertEquals("next", unsentAfter("hello\nnext", "hello"))
    }

    @Test
    fun anEditedSubmissionIsKeptWhole() {
        assertEquals("help", unsentAfter("help", "hello"))
    }
}
