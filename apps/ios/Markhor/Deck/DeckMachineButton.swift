import UIKit

/* one symbol for the machine; a tap shows its name */
final class DeckMachineButton: UIButton {
    override init(frame: CGRect) {
        super.init(frame: frame)
        setPreferredSymbolConfiguration(UIImage.SymbolConfiguration(textStyle: .footnote), forImageIn: .normal)
        contentEdgeInsets = UIEdgeInsets(top: 2, left: 4, bottom: 2, right: 4)
        showsMenuAsPrimaryAction = true
        tintColor = .r4(\.muted)
        setContentHuggingPriority(.required, for: .horizontal)
        setContentCompressionResistancePriority(.required, for: .horizontal)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (button: DeckMachineButton, _) in
            button.tintColor = .r4(\.muted)
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(serverName: String?) {
        guard let serverName else {
            isHidden = true
            return
        }

        isHidden = false
        setImage(UIImage(systemName: ServerMachineKind.of(name: serverName).symbol), for: .normal)
        accessibilityLabel = "Runs on \(serverName)"
        menu = UIMenu(children: [UIAction(title: serverName, attributes: .disabled) { _ in }])
    }
}
