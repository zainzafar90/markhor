package local.markhor.mobile.schedule

import local.markhor.mobile.core.ScheduleRow
import org.junit.Assert.assertEquals
import org.junit.Test

class ScheduleMergeTest {
    private fun row(id: String, enabled: Boolean, version: ULong) = ScheduleRow(id, id, enabled, version, null, null, null)

    @Test
    fun aStaleReadNeverReplacesANewerRow() {
        val merged = mergeScheduleRows(listOf(row("a", false, 2uL)), listOf(row("a", true, 1uL)))

        assertEquals(listOf(row("a", false, 2uL)), merged)
    }

    @Test
    fun newerAndNewRowsAreTaken() {
        val merged = mergeScheduleRows(listOf(row("a", true, 1uL)), listOf(row("a", false, 2uL), row("b", true, 1uL)))

        assertEquals(listOf(row("a", false, 2uL), row("b", true, 1uL)), merged)
    }
}
