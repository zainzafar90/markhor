import UIKit

/* one icon for the machine; a tap shows its name */
final class DeckMachineButton: UIButton {
    override init(frame: CGRect) {
        super.init(frame: frame)
        contentEdgeInsets = UIEdgeInsets(top: 0, left: 2, bottom: 0, right: 2)
        heightAnchor.constraint(equalToConstant: 18).isActive = true
        showsMenuAsPrimaryAction = true
        tintColor = .r4(\.muted)
        setContentHuggingPriority(.required, for: .horizontal)
        setContentCompressionResistancePriority(.required, for: .horizontal)
    }

    /* hit area taller than the line */
    override func point(inside point: CGPoint, with event: UIEvent?) -> Bool {
        bounds.insetBy(dx: -8, dy: -14).contains(point)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(serverName: String?, tint: UIColor) {
        guard let serverName else {
            isHidden = true
            return
        }

        isHidden = false
        setImage(ServerMachineKind.of(name: serverName).icon.image(size: 16), for: .normal)
        tintColor = tint
        accessibilityLabel = "Runs on \(serverName)"
        menu = UIMenu(children: [UIAction(title: serverName, attributes: .disabled) { _ in }])
    }
}
