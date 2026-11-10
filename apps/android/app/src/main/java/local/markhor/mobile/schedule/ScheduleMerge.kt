package local.markhor.mobile.schedule

import local.markhor.mobile.core.ScheduleRow

fun mergeScheduleRows(current: List<ScheduleRow>, incoming: List<ScheduleRow>): List<ScheduleRow> {
    val known = current.associateBy { it.taskId }

    return incoming.map { row -> known[row.taskId]?.takeIf { it.version > row.version } ?: row }
}
