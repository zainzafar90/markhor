import UIKit

final class DeckBanner: UIView {
    private let label = UILabel()
    private lazy var collapsed = heightAnchor.constraint(equalToConstant: 0)

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = .r4(\.raised)
        label.font = R4Font.ui(13, .regular, style: .footnote)
        label.textColor = .r4(\.muted)
        label.numberOfLines = 2
        label.translatesAutoresizingMaskIntoConstraints = false
        addSubview(label)
        clipsToBounds = true
        alpha = 0

        let top = label.topAnchor.constraint(equalTo: topAnchor, constant: 8)
        let bottom = label.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -8)

        /* yield to the collapsed height */
        [top, bottom].forEach { $0.priority = UILayoutPriority(999) }
        NSLayoutConstraint.activate([
            label.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 20),
            label.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -20),
            top, bottom, collapsed,
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    static func message(for snapshot: InboxSnapshot, connection: ConnectionState, notice: String?) -> String? {
        if let notice {
            return notice
        }

        if let offline = offlineMessage(snapshot.offlineServers) {
            return offline
        }

        switch connection {
        case .offline: return "Offline. Showing the last list."
        case .reconnecting: return "Reconnecting. Showing the last list."
        default: break
        }

        if snapshot.updating {
            return "Updating"
        }

        return snapshot.serverNewer ? "This server is newer than the app. Some things may be missing." : nil
    }

    private static func offlineMessage(_ names: [String]) -> String? {
        switch names.count {
        case 0: nil
        case 1: "\(names[0]) is offline. Its chats may be out of date."
        default: "\(names.count) servers are offline."
        }
    }

    /* takes its own height so the list starts below it */
    func show(_ message: String?) {
        if let message {
            label.text = message
        }

        collapsed.isActive = message == nil
        label.isAccessibilityElement = message != nil

        UIView.animate(withDuration: UIAccessibility.isReduceMotionEnabled ? 0 : 0.2) {
            self.alpha = message == nil ? 0 : 1
            self.superview?.layoutIfNeeded()
        }
    }
}
