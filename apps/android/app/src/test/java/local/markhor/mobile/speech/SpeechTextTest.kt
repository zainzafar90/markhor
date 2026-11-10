package local.markhor.mobile.speech

import local.markhor.mobile.core.InlineSpan
import local.markhor.mobile.core.RichBlock
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class SpeechTextTest {
    private fun para(text: String) = RichBlock.Paragraph(listOf(InlineSpan(text, false, false, false, false, null)))

    @Test
    fun codeBlocksAreDropped() {
        assertEquals("Run this.", speechText(listOf(para("Run this."), RichBlock.Code(null, "rm -rf /"))))
    }

    @Test
    fun codeOnlyReplyIsEmpty() {
        assertEquals("", speechText(listOf(RichBlock.Code(null, "x"), RichBlock.Rule)))
    }

    @Test
    fun linkAddressesBecomeALink() {
        assertEquals("see a link now", cleanSpeech("see https://example.com/a now"))
        assertEquals("a link", cleanSpeech("(https://x.io)"))
    }

    @Test
    fun marksAreStrippedButUnderscoresStay() {
        assertEquals("bold snake_case x", cleanSpeech("**bold** snake_case `x`"))
    }

    @Test
    fun shortTextIsOneChunkPerParagraph() {
        assertEquals(listOf("a b", "c"), speechChunks("a b\n\nc", 10))
    }

    @Test
    fun longParagraphSplitsOnWordsWithinTheLimit() {
        val chunks = speechChunks("aaa bbb ccc ddd", 7)

        assertEquals(listOf("aaa bbb", "ccc ddd"), chunks)
        assertTrue(speechChunks("x".repeat(25), 10).all { it.length <= 10 })
    }
}
