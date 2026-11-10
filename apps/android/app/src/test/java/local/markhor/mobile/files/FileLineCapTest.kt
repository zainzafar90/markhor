package local.markhor.mobile.files

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class FileLineCapTest {
    @Test
    fun shortLinesPassThrough() {
        val lines = listOf("a", "b")

        assertSame(lines, capLines(lines))
        assertFalse(hasCutLines(lines))
    }

    @Test
    fun longLinesAreCut() {
        val lines = listOf("x".repeat(MAX_LINE_CHARS + 5), "y")

        assertTrue(hasCutLines(lines))
        assertEquals(listOf(MAX_LINE_CHARS, 1), capLines(lines).map { it.length })
    }

    @Test
    fun hiddenTextIsNotSearched() {
        val lines = listOf("a".repeat(MAX_LINE_CHARS) + "needle")

        assertTrue(findMatches(capLines(lines), "needle").isEmpty())
    }

    @Test
    fun scrollOffsetTracksColumn() {
        assertEquals(0, matchScrollPx(7f, 2, 0f))
        assertEquals(7 * 96 + 12, matchScrollPx(7f, 100, 12f))
    }

    @Test
    fun displayColumnExpandsTabsBeforeTheMatch() {
        val line = "\t".repeat(40) + "needle"

        assertEquals(160, displayColumn(line, 40))
        assertEquals(3, displayColumn("abcdef", 3))
    }
}
