import UIKit

/* code blocks and inline code only */
enum ChatCodeFont: String, CaseIterable {
    case system, classic

    static let didChange = Notification.Name("markhor.chatCodeFont.didChange")
    private static let key = "markhor.chatCodeFont"
    private static var cached = load()

    static var current: ChatCodeFont {
        get { cached }
        set {
            cached = newValue
            UserDefaults.standard.set(newValue.rawValue, forKey: key)
            NotificationCenter.default.post(name: didChange, object: nil)
        }
    }

    var title: String {
        self == .system ? "System mono" : "Menlo"
    }

    func font(_ size: CGFloat, style: UIFont.TextStyle = .body) -> UIFont {
        guard self == .classic, let menlo = UIFont(name: "Menlo-Regular", size: size) else {
            return R4Font.mono(size, .regular, style: style)
        }

        return UIFontMetrics(forTextStyle: style).scaledFont(for: menlo)
    }

    private static func load() -> ChatCodeFont {
        ChatCodeFont(rawValue: UserDefaults.standard.string(forKey: key) ?? "") ?? .system
    }
}
