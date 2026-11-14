import UIKit

/* name and size; opens the file viewer */
final class ChatFileLineView: UIButton {
    private let file: FileCardFile
    private let actions: ChatRowActions

    init(file: FileCardFile, actions: ChatRowActions) {
        self.file = file
        self.actions = actions
        super.init(frame: .zero)

        let icon = UIImageView(image: LucideIcon.file.image)
        let name = UILabel()
        let size = UILabel()

        icon.tintColor = .r4(\.muted)
        icon.setContentHuggingPriority(.required, for: .horizontal)
        name.text = file.name
        name.lineBreakMode = .byTruncatingMiddle
        name.font = R4Font.ui(14, .regular, style: .subheadline)
        name.textColor = .r4(\.text)
        size.text = ChatFileCardRules.sizeText(file.size)
        size.font = R4Font.ui(12, .regular, style: .caption1)
        size.textColor = .r4(\.muted)
        size.setContentHuggingPriority(.required, for: .horizontal)
        size.setContentCompressionResistancePriority(.required, for: .horizontal)

        let row = UIStackView(arrangedSubviews: [icon, name, size])

        row.spacing = 8
        row.alignment = .center
        row.isUserInteractionEnabled = false
        row.pin(to: self, top: 12, bottom: 12, side: 12)
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.cornerRadius = R4Theme.radii.panel
        layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        accessibilityLabel = "Open file \(file.name), \(size.text ?? "")"
        addAction(UIAction { [weak self] _ in self.map { $0.actions.openProjectFile($0.file.path) } }, for: .touchUpInside)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatFileLineView, _) in
            view.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: view.traitCollection).cgColor
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.55 : 1 }
    }
}
