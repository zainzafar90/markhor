import UIKit

final class DeckBanner: UIView {
    private let label = UILabel()

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = .r4(\.raised)
        label.font = R4Font.ui(13, .regular, style: .footnote)
        label.textColor = .r4(\.muted)
        label.numberOfLines = 2
        label.translatesAutoresizingMaskIntoConstraints = false
        addSubview(label)

        NSLayoutConstraint.activate([
            label.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 20),
            label.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -20),
            label.topAnchor.constraint(equalTo: topAnchor, constant: 8),
            label.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -8),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    static func message(for snapshot: InboxSnapshot, connection: ConnectionState, lostServer: String?) -> String? {
        if let lostServer {
            return "\(lostServer) unpaired this phone."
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

    func show(_ message: String?) {
        let target = message == nil ? 0 : 1.0

        if let message {
            label.text = message
        }

        UIView.animate(withDuration: UIAccessibility.isReduceMotionEnabled ? 0 : 0.15) {
            self.alpha = target
            self.isHidden = message == nil
        }
    }
}
