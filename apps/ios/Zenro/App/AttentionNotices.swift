import Foundation
import UserNotifications

/* S13: local notices, chat title only; the words of a chat never leave the app */
enum AttentionNotices {
    private static let askedKey = "zenro.notices.asked"
    private static let leftKey = "zenro.notices.leftWhileRunning"

    static func url(for id: String) -> String {
        "zenro://chat/\(id)"
    }

    static func body(_ alert: AttentionAlert) -> String {
        alert.failed ? "Failed" : "Needs you"
    }

    /* permission is owed after the first leave with a chat running */
    static func noteLeft(chatRunning: Bool) {
        if chatRunning, !UserDefaults.standard.bool(forKey: askedKey) {
            UserDefaults.standard.set(true, forKey: leftKey)
        }
    }

    static func askIfOwed() async {
        let defaults = UserDefaults.standard

        guard defaults.bool(forKey: leftKey), !defaults.bool(forKey: askedKey) else {
            return
        }

        defaults.set(true, forKey: askedKey)
        defaults.set(false, forKey: leftKey)

        do {
            _ = try await UNUserNotificationCenter.current().requestAuthorization(options: [.alert])
        } catch {
            CoreLog.failed("notice-permission", error)
        }
    }

    /* one per chat; a newer notice for the same chat replaces the old */
    static func post(_ alerts: [AttentionAlert], after delay: TimeInterval = 0) async {
        let center = UNUserNotificationCenter.current()
        let status = await center.notificationSettings().authorizationStatus

        guard status == .authorized || status == .provisional else {
            return
        }

        for alert in alerts {
            let content = UNMutableNotificationContent()

            content.title = alert.title
            content.body = body(alert)
            content.userInfo = ["url": url(for: alert.id)]
            content.threadIdentifier = "attention"

            let trigger = delay > 0 ? UNTimeIntervalNotificationTrigger(timeInterval: delay, repeats: false) : nil

            do {
                try await center.add(UNNotificationRequest(identifier: "chat-\(alert.id)", content: content, trigger: trigger))
            } catch {
                CoreLog.failed("notice-post", error)
            }
        }
    }
}
