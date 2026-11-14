import UIKit

/* accent fill with text; dim when empty */
final class ComposerSendButton: UIButton {
    enum Kind {
        case send
        case queue
        case steer
        case stop
    }

    init() {
        super.init(frame: .zero)

        let side = GlassMetrics.composerButton

        layer.cornerRadius = side / 2
        layer.cornerCurve = .continuous
        widthAnchor.constraint(equalToConstant: side).isActive = true
        heightAnchor.constraint(equalToConstant: side).isActive = true
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ kind: Kind, enabled: Bool) {
        let icon = kind == .stop ? LucideIcon.square : .arrowUp

        setImage(icon.image(size: 18), for: .normal)
        isEnabled = enabled
        backgroundColor = enabled ? .r4(\.accent) : ComposerPill.fill
        tintColor = enabled ? .r4(\.ground) : .r4(\.faint)
        accessibilityLabel = Self.label(kind)
    }

    private static func label(_ kind: Kind) -> String {
        switch kind {
        case .send: "Send"
        case .queue: "Queue message"
        case .steer: "Steer"
        case .stop: "Stop"
        }
    }
}
