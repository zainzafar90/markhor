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

    @Test
    fun aReplacementDraftSharingThePrefixIsKeptWhole() {
        val span = SubmittedSpan("go")

        span.note("")
        span.note("goodbye")

        assertEquals("goodbye", span.unsentAfter("goodbye"))
    }

    @Test
    fun typingAfterTheSubmittedTextStillKeepsOnlyTheNewText() {
        val span = SubmittedSpan("go")

        span.note("go\nnext")

        assertEquals("next", span.unsentAfter("go\nnext"))
    }
}
