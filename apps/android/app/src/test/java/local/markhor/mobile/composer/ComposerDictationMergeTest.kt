package local.markhor.mobile.composer

import org.junit.Test
import org.junit.Assert.assertEquals

class ComposerDictationMergeTest {
    @Test
    fun insertsAtTheCaretWithSpaces() {
        val merged = mergeDictation("fix the", "bug", "login")

        assertEquals("fix the login bug", merged.text)
        assertEquals("fix the login".length, merged.caret)
    }

    @Test
    fun emptyDraftTakesTheTranscriptAlone() {
        assertEquals("hello", mergeDictation("", "", " hello ").text)
    }

    @Test
    fun noExtraSpaceNextToWhitespace() {
        assertEquals("a\nx b", mergeDictation("a\n", " b", "x").text)
    }

    @Test
    fun emptyTranscriptRestoresTheDraft() {
        val merged = mergeDictation("a", "b", "  ")

        assertEquals("ab", merged.text)
        assertEquals(1, merged.caret)
    }
}
