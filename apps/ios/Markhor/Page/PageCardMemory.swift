import Foundation

/* titles and refusals live in memory for this run only */
@MainActor
enum PageCardMemory {
    static let changed = Notification.Name("PageCardMemoryChanged")
    private static var titles: [String: String] = [:]
    private static var refused: Set<String> = []

    static func key(chat: String, path: String) -> String {
        "\(chat)|\(path)"
    }

    static func title(for key: String) -> String? {
        titles[key]
    }

    static func isRefused(_ key: String) -> Bool {
        refused.contains(key)
    }

    static func remember(title: String, for key: String) {
        titles[key] = title
        refused.remove(key)
        NotificationCenter.default.post(name: changed, object: key)
    }

    static func markRefused(_ key: String) {
        refused.insert(key)
        NotificationCenter.default.post(name: changed, object: key)
    }

    static func reset() {
        titles = [:]
        refused = []
    }
}
