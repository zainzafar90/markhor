package local.markhor.mobile.schedule

import java.time.ZoneId
import java.util.Locale
import local.markhor.mobile.core.ScheduleRow
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ScheduleTextTest {
    private fun row(enabled: Boolean = true, next: String? = "2026-11-11T09:00:00Z", paused: String? = null, last: String? = null) =
        ScheduleRow("t1", "Nightly", enabled, 1uL, next, paused, last)

    @Test
    fun anEnabledTaskNamesItsLocalNextRun() {
        val text = nextRunText(row(), ZoneId.of("UTC"), Locale.US)

        assertTrue(text.startsWith("Next ") && text.contains("9:00"))
    }

    @Test
    fun offAndPausedTasksSaySo() {
        assertEquals("Off", nextRunText(row(enabled = false), ZoneId.of("UTC"), Locale.US))
        assertEquals("Paused: limit reached", nextRunText(row(paused = "limit reached"), ZoneId.of("UTC"), Locale.US))
    }

    @Test
    fun lastResultReadsPlainly() {
        assertEquals("Has not run yet", lastRunText(row()))
        assertEquals("Last run failed: offline", lastRunText(row(last = "failed: offline")))
    }
}
