import Foundation

enum ChatResumeNote {
    static let idle = "Sends Continue once a usage limit resets."

    /* nil: no waiting resume to announce */
    static func text(_ state: ResumeState?, zone: TimeZone = .current, locale: Locale = .current) -> String? {
        guard let at = state?.armed?.resumesAt else {
            return nil
        }

        guard let date = ISO8601DateFormatter().date(from: at) else {
            return "Resume is waiting"
        }

        let style = Date.FormatStyle(date: .abbreviated, time: .shortened, locale: locale, timeZone: zone)

        return "Resumes at \(date.formatted(style))"
    }

    static func cancelableTask(_ state: ResumeState?) -> String? {
        state?.armed?.taskId
    }
}
