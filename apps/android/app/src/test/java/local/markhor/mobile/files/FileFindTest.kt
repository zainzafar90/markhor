package local.markhor.mobile.files

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class FileFindTest {
    @Test
    fun matchIgnoresCaseAndFindsEveryOccurrence() {
        val found = findMatches(listOf("Foo foo", "bar", "FOO"), "foo")

        assertEquals(listOf(FindMatch(0, 0), FindMatch(0, 4), FindMatch(2, 0)), found)
    }

    @Test
    fun emptyQueryAndMissesFindNothing() {
        assertTrue(findMatches(listOf("a"), "").isEmpty())
        assertTrue(findMatches(listOf("a"), "z").isEmpty())
    }

    @Test
    fun occurrencesDoNotOverlap() {
        assertEquals(1, findMatches(listOf("aaa"), "aa").size)
    }

    @Test
    fun matchCountIsCapped() {
        val lines = List(MAX_FIND_MATCHES + 10) { "x" }

        assertEquals(MAX_FIND_MATCHES, findMatches(lines, "x").size)
    }

    @Test
    fun stepsWrapAround() {
        assertEquals(0, nextMatch(2, 3))
        assertEquals(2, previousMatch(0, 3))
        assertEquals(0, nextMatch(0, 0))
        assertEquals(0, previousMatch(0, 0))
    }

    @Test
    fun aHugeLineStaysUnderTheComposeLimit() {
        assertEquals(MAX_ROW_PX, clampedRowPx(7f, 100_000, 24f))
        assertEquals(7 * 12 + 24, clampedRowPx(7f, 10, 24f))
    }
}
