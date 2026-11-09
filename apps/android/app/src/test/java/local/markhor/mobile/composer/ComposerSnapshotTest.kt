package local.markhor.mobile.composer

import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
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

    private fun at(text: String, from: Int = text.length, to: Int = from) =
        TextFieldValue(text, TextRange(from, to))

    @Test
    fun aReplacementDraftSharingThePrefixIsKeptWhole() {
        val span = SubmittedSpan("go")

        span.note(at("go"), at(""))
        span.note(at(""), at("goodbye"))

        assertEquals("goodbye", span.unsentAfter("goodbye"))
    }

    @Test
    fun aOneStepPasteOverTheSelectedTextIsKeptWhole() {
        val span = SubmittedSpan("go")

        span.note(at("go", 0, 2), at("goodbye"))

        assertEquals("goodbye", span.unsentAfter("goodbye"))
    }

    @Test
    fun typingAfterTheSubmittedTextStillKeepsOnlyTheNewText() {
        val span = SubmittedSpan("go")

        span.note(at("go"), at("go\nnext"))

        assertEquals("next", span.unsentAfter("go\nnext"))
    }

    @Test
    fun selectingTheSentTextWithoutEditingStillTrimsIt() {
        val span = SubmittedSpan("go")

        span.note(at("go"), at("go", 0, 2))
        span.note(at("go", 0, 2), at("go"))

        assertEquals("", span.unsentAfter("go"))
    }
}
