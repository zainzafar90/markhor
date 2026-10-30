import UIKit

/* agent mark, the model's real label, a chevron; opens chat settings */
final class ComposerModelChip: UIControl {
    private let mark = AgentMarkView(size: 16)
    private let label = UILabel()
    private let chevron = UIImageView(image: LucideIcon.chevronDown.image)

    init() {
        super.init(frame: .zero)
        label.font = R4Font.ui(15, .medium, style: .subheadline)
        label.lineBreakMode = .byTruncatingTail
        label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        chevron.contentMode = .scaleAspectFit
        chevron.widthAnchor.constraint(equalToConstant: 12).isActive = true

        let row = UIStackView(arrangedSubviews: [mark, label, chevron])

        row.spacing = 6
        row.alignment = .center
        row.isUserInteractionEnabled = false
        row.pin(to: self, top: 0, bottom: 0, side: 8)
        heightAnchor.constraint(greaterThanOrEqualToConstant: 36).isActive = true
        accessibilityTraits = .button
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chip: ComposerModelChip, _) in
            chip.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.55 : 1 }
    }

    func show(agent: AgentKind, title: String, enabled: Bool) {
        mark.configure(agent, tint: agent.keepsOwnColor ? .r4(\.accent) : .r4(\.muted))
        label.text = title
        isEnabled = enabled
        alpha = enabled ? 1 : 0.5
        accessibilityLabel = "Model \(title)"
    }

    private func recolor() {
        label.textColor = .r4(\.text)
        chevron.tintColor = .r4(\.muted)
    }
}
