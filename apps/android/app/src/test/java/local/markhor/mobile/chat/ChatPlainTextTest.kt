package local.markhor.mobile.chat

import local.markhor.mobile.core.ListItem
import local.markhor.mobile.core.RichBlock
import local.markhor.mobile.core.InlineSpan
import org.junit.Assert.assertEquals
import org.junit.Test

class ChatPlainTextTest {
    private fun span(text: String) = InlineSpan(text, bold = true, italic = false, strike = false, code = false, link = null)

    @Test
    fun joinsBlocksWithBlankLines() {
        val blocks = listOf(RichBlock.Paragraph(listOf(span("Hi "), span("there"))), RichBlock.Code(null, "x = 1"))

        assertEquals("Hi there\n\nx = 1", plainText(blocks))
    }

    @Test
    fun marksTasksAndNumbers() {
        val item = { checked: Boolean? -> ListItem(checked, listOf(RichBlock.Paragraph(listOf(span("a"))))) }

        assertEquals("[x] a\n[ ] a", plainText(listOf(RichBlock.Bullets(false, null, listOf(item(true), item(false))))))
        assertEquals("3. a\n4. a", plainText(listOf(RichBlock.Bullets(true, 3uL, listOf(item(null), item(null))))))
    }
}
