package local.markhor.mobile.deck

import org.junit.Assert.assertEquals
import org.junit.Test

class DeckTimeTest {
    @Test
    fun agoUsesTheLargestWholeUnit() {
        assertEquals("now", agoText(1_000_000, 990_000))
        assertEquals("5m", agoText(1_000_000, 700_000))
        assertEquals("2h", agoText(8_000_000, 100_000))
        assertEquals("3d", agoText(300_000_000, 0))
    }

    @Test
    fun futureTimesNeverGoNegative() {
        assertEquals("now", agoText(0, 5_000))
    }
}
