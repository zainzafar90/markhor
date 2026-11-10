import Foundation

enum ScheduleText {
    static func next(_ row: ScheduleRow, zone: TimeZone = .current, locale: Locale = .current) -> String {
        if let reason = row.pausedReason {
            return "Paused: \(reason)"
        }

        if !row.enabled {
            return "Off"
        }

        guard let at = row.nextDueAt else {
            return "No run planned"
        }

        guard let date = ISO8601DateFormatter().date(from: at) else {
            return "Next run is set"
        }

        let style = Date.FormatStyle(date: .abbreviated, time: .shortened, locale: locale, timeZone: zone)

        return "Next \(date.formatted(style))"
    }

    static func last(_ row: ScheduleRow) -> String {
        row.lastResult.map { "Last run \($0)" } ?? "Has not run yet"
    }
}
