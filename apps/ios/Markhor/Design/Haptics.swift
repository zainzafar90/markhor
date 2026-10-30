import UIKit

enum Haptics {
    private static let key = "markhor.haptics"

    static var enabled: Bool {
        get { UserDefaults.standard.object(forKey: key) as? Bool ?? true }
        set { UserDefaults.standard.set(newValue, forKey: key) }
    }

    static func allow() {
        notify(.success)
    }

    static func deny() {
        impact(.rigid)
    }

    static func needsYou() {
        notify(.warning)
    }

    static func send() {
        impact(.light)
    }

    static func stop() {
        impact(.medium)
    }

    static func tick() {
        guard enabled else {
            return
        }

        UISelectionFeedbackGenerator().selectionChanged()
    }

    private static func notify(_ type: UINotificationFeedbackGenerator.FeedbackType) {
        guard enabled else {
            return
        }

        UINotificationFeedbackGenerator().notificationOccurred(type)
    }

    private static func impact(_ style: UIImpactFeedbackGenerator.FeedbackStyle) {
        guard enabled else {
            return
        }

        UIImpactFeedbackGenerator(style: style).impactOccurred()
    }
}
