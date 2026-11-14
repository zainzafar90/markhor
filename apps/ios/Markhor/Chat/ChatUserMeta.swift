import UIKit

/* agent and time of a sent message, shown in its menu */
enum ChatUserMeta {
    struct Parts: Equatable {
        let sender: String?
        let time: String?

        var isEmpty: Bool {
            sender == nil && time == nil
        }

        var menuTitle: String? {
            let words = [sender.map { "Sent to \($0)" }, time].compactMap { $0 }

            return words.isEmpty ? nil : words.joined(separator: ", ")
        }

        var speech: String {
            var words = ["You"]

            if let time {
                words.append(time)
            }

            if let sender {
                words.append("sent to \(sender)")
            }

            return words.joined(separator: ", ")
        }
    }

    static func parts(
        agent: AgentKind?, sentAt: String?, now: Date = Date(), zone: TimeZone = .current,
        locale: Locale = .current
    ) -> Parts {
        Parts(
            sender: agent?.displayName,
            time: sentAt.flatMap { time($0, now: now, zone: zone, locale: locale) }
        )
    }

    private static func time(_ at: String, now: Date, zone: TimeZone, locale: Locale) -> String? {
        guard let date = ISO8601DateFormatter().date(from: at) else {
            return nil
        }

        var calendar = Calendar(identifier: .gregorian)

        calendar.timeZone = zone

        let today = calendar.isDate(date, inSameDayAs: now)
        let style = Date.FormatStyle(
            date: today ? .omitted : .abbreviated, time: .shortened, locale: locale, timeZone: zone
        )

        return date.formatted(style)
    }

    /* disabled first row of the long-press menu */
    static func menuAction(for body: RowBody) -> UIAction? {
        guard case .user(_, _, _, _, let sentAt, _, let agent) = body,
              let title = parts(agent: agent, sentAt: sentAt).menuTitle
        else {
            return nil
        }

        return UIAction(title: title, image: agent.flatMap { UIImage(named: $0.markAsset) }, attributes: .disabled) { _ in }
    }
}
