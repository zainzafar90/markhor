package local.markhor.mobile.schedule

import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.DateTimeParseException
import java.time.format.FormatStyle
import java.util.Locale
import local.markhor.mobile.core.ScheduleRow

fun nextRunText(row: ScheduleRow, zone: ZoneId, locale: Locale): String {
    val at = row.nextDueAt

    return when {
        row.pausedReason != null -> "Paused: ${row.pausedReason}"
        !row.enabled -> "Off"
        at == null -> "No run planned"
        else -> try {
            val time = DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT).withLocale(locale).withZone(zone)

            "Next ${time.format(Instant.parse(at))}"
        } catch (_: DateTimeParseException) {
            "Next run is set"
        }
    }
}

fun lastRunText(row: ScheduleRow): String = row.lastResult?.let { "Last run $it" } ?: "Has not run yet"
