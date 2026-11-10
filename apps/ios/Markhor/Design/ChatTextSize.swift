import UIKit

/* multiplies Dynamic Type, never replaces it */
enum ChatTextSize: String, CaseIterable {
    case small, standard, large, larger

    static let didChange = Notification.Name("markhor.chatTextSize.didChange")
    private static let key = "markhor.chatTextSize"
    private static var cached = load()

    static var current: ChatTextSize {
        get { cached }
        set {
            cached = newValue
            UserDefaults.standard.set(newValue.rawValue, forKey: key)
            NotificationCenter.default.post(name: didChange, object: nil)
        }
    }

    var title: String {
        rawValue.capitalized
    }

    var factor: CGFloat {
        switch self {
        case .small: 0.9
        case .standard: 1
        case .large: 1.15
        case .larger: 1.3
        }
    }

    private static func load() -> ChatTextSize {
        ChatTextSize(rawValue: UserDefaults.standard.string(forKey: key) ?? "") ?? .standard
    }
}
