import Foundation
import UserNotifications

/* S13: local notices; the words of a chat never leave the app */
enum AttentionNotices {
    private static let askedKey = "markhor.notices.asked"
    private static let leftKey = "markhor.notices.leftWhileRunning"

    static func identifier(_ alert: AttentionAlert) -> String {
        "chat-\(alert.id)"
    }

    static func content(for alert: AttentionAlert) -> UNMutableNotificationContent {
        let content = UNMutableNotificationContent()

        content.title = AttentionNotice.title
        content.body = AttentionNotice.body(failed: alert.failed)
        content.userInfo = ["url": AttentionNotice.link(chatId: alert.id, pairingId: alert.pairingId)]
        content.threadIdentifier = "attention"

        return content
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

    /* one per chat; a newer notice replaces the old; returns the ones iOS took */
    static func post(_ alerts: [AttentionAlert], after delay: TimeInterval = 0) async -> [AttentionAlert] {
        let center = UNUserNotificationCenter.current()
        let status = await center.notificationSettings().authorizationStatus
        var accepted: [AttentionAlert] = []

        guard status == .authorized || status == .provisional else {
            return accepted
        }

        for alert in alerts {
            let trigger = delay > 0 ? UNTimeIntervalNotificationTrigger(timeInterval: delay, repeats: false) : nil
            let request = UNNotificationRequest(identifier: identifier(alert), content: content(for: alert), trigger: trigger)

            do {
                try await center.add(request)
                accepted.append(alert)
            } catch {
                CoreLog.failed("notice-post", error)
            }
        }

        return accepted
    }

    static func remove(_ alerts: [AttentionAlert]) {
        let ids = alerts.map(identifier)
        let center = UNUserNotificationCenter.current()

        center.removePendingNotificationRequests(withIdentifiers: ids)
        center.removeDeliveredNotifications(withIdentifiers: ids)
    }

    /* the pairing changed: nothing from the old one stays */
    static func clearAll() {
        let center = UNUserNotificationCenter.current()

        center.removeAllPendingNotificationRequests()
        center.removeAllDeliveredNotifications()
    }
}
