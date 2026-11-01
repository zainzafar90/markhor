package local.markhor.mobile.deck

import org.junit.Test
import local.markhor.mobile.core.AwayReason
import local.markhor.mobile.core.AwayStop
import local.markhor.mobile.core.AwaySummary
import org.junit.Assert.assertEquals

class AwayTextTest {
    private val away = AwaySummary(
        label = "2h 14m",
        sinceMs = 0L,
        needsYou = 2u,
        failed = 1u,
        stops = List(6) { AwayStop("c$it", "", AwayReason.FINISHED) },
    )

    @Test
    fun rowReadsAwayAndChangedCount() {
        assertEquals("Away 2h 14m · 6 changed", awayRowText(away))
        assertEquals("2 need you, 1 failed", awayDetailText(away))
    }

    @Test
    fun everyReasonHasItsWords() {
        assertEquals("asked you", awayTag(AwayReason.ASKED))
        assertEquals("back from shelf", awayTag(AwayReason.BACK))
    }
}
