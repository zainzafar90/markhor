import UIKit

/* primary = text colour on ground, never accent */
final class ComposerSendButton: UIButton {
    enum Kind {
        case send
        case queue
        case steer
        case stop
    }

    init() {
        super.init(frame: .zero)
        layer.cornerRadius = 18
        widthAnchor.constraint(equalToConstant: 36).isActive = true
        heightAnchor.constraint(equalToConstant: 36).isActive = true
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ kind: Kind, enabled: Bool) {
        let icon = kind == .stop ? LucideIcon.square : .arrowUp

        setImage(icon.image, for: .normal)
        isEnabled = enabled
        backgroundColor = enabled ? .r4(\.text) : .r4(\.raised)
        tintColor = enabled ? .r4(\.ground) : .r4(\.faint)
        accessibilityLabel = Self.label(kind)
    }

    private static func label(_ kind: Kind) -> String {
        switch kind {
        case .send: "Send"
        case .queue: "Queue message"
        case .steer: "Steer"
        case .stop: "Stop response"
        }
    }
}
