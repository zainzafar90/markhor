package local.markhor.mobile.files

import local.markhor.mobile.core.CodeKind
import local.markhor.mobile.core.CodeSpan
import org.junit.Assert.assertEquals
import org.junit.Test

class FileColourTest {
    @Test
    fun languageComesFromTheExtension() {
        assertEquals("rs", fileLanguage("src/main.rs"))
        assertEquals(null, fileLanguage("Makefile"))
        assertEquals(null, fileLanguage("a.d/Makefile"))
    }

    @Test
    fun aSpanAcrossLinesIsCutPerLine() {
        val spans = listOf(CodeSpan(2u, 7u, CodeKind.COMMENT))
        val split = splitSpans(spans, listOf("ab", "cd", "ef"))

        assertEquals(0, split[0].size)
        assertEquals(listOf(CodeSpan(0u, 2u, CodeKind.COMMENT)), split[1])
        assertEquals(listOf(CodeSpan(0u, 1u, CodeKind.COMMENT)), split[2])
    }
}
