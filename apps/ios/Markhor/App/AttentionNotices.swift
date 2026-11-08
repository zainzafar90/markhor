import Foundation
import UserNotifications

/* chat words never leave the app */
enum AttentionNotices {
    private static let askedKey = "markhor.notices.asked"
    private static let leftKey = "markhor.notices.leftWhileRunning"

    static func identifier(_ alert: AttentionAlert) -> String {
        "\(prefix(alert.pairingId))\(alert.id)"
    }

    private static func prefix(_ pairingId: String) -> String {
        "chat-\(pairingId)-"
    }

    static func belongs(_ identifier: String, to pairingIds: Set<String>) -> Bool {
        pairingIds.contains { identifier.hasPrefix(prefix($0)) }
    }

    static func content(for alert: AttentionAlert) -> UNMutableNotificationContent {
        let content = UNMutableNotificationContent()

        content.title = AttentionNotice.title
        content.body = AttentionNotice.body(failed: alert.failed)
        content.userInfo = ["url": AttentionNotice.link(chatId: alert.id, pairingId: alert.pairingId)]
        content.threadIdentifier = "attention"

        return content
    }

    /* permission owed after first leave while running */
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

    /* one per chat; newer replaces older */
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

    /* chat notices left by a pairing that no longer exists */
    static func stale(_ identifiers: [String], keeping pairingIds: Set<String>) -> [String] {
        identifiers.filter { $0.hasPrefix("chat-") && !belongs($0, to: pairingIds) }
    }

    /* after a restart, drop notices of dropped pairings */
    static func reconcile(keeping pairingIds: Set<String>) {
        let center = UNUserNotificationCenter.current()

        center.getPendingNotificationRequests { requests in
            center.removePendingNotificationRequests(withIdentifiers: stale(requests.map(\.identifier), keeping: pairingIds))
        }
        center.getDeliveredNotifications { delivered in
            center.removeDeliveredNotifications(withIdentifiers: stale(delivered.map(\.request.identifier), keeping: pairingIds))
        }
    }

    /* other servers' notices stay */
    static func clear(pairingIds: Set<String>) {
        let center = UNUserNotificationCenter.current()

        center.getPendingNotificationRequests { requests in
            center.removePendingNotificationRequests(
                withIdentifiers: requests.map(\.identifier).filter { belongs($0, to: pairingIds) }
            )
        }
        center.getDeliveredNotifications { delivered in
            center.removeDeliveredNotifications(
                withIdentifiers: delivered.map(\.request.identifier).filter { belongs($0, to: pairingIds) }
            )
        }
    }

    static func clearAll() {
        let center = UNUserNotificationCenter.current()

        center.removeAllPendingNotificationRequests()
        center.removeAllDeliveredNotifications()
    }
}
