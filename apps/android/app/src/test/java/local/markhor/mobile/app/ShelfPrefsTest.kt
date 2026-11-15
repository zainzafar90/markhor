package local.markhor.mobile.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ShelfPrefsTest {
    @Test
    fun defaultsMatchTheCore() {
        val rule = ShelfPrefs().rule()

        assertEquals(3u, rule.afterDays)
        assertTrue(rule.keepOpenPrs)
        assertTrue(rule.keptChats.isEmpty())
    }

    @Test
    fun neverMeansNoIdleLimit() {
        assertNull(ShelfPrefs(ShelveAfter.Never, false).rule().afterDays)
    }

    @Test
    fun choicesMatchTheWebDays() {
        assertEquals(listOf(1u, 3u, 7u, 14u, null), ShelveAfter.entries.map { it.days })
    }
}
