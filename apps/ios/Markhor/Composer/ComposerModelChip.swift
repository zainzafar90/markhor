import UIKit

/* model name in text, effort muted */
final class ComposerModelChip: UIControl {
    private let label = UILabel()
    private var parts = ComposerPillParts(name: "", effort: nil)

    init() {
        super.init(frame: .zero)
        label.lineBreakMode = .byTruncatingTail
        label.adjustsFontForContentSizeCategory = true
        label.maximumContentSizeCategory = .extraExtraExtraLarge
        label.isUserInteractionEnabled = false
        label.translatesAutoresizingMaskIntoConstraints = false
        label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        addSubview(label)
        layer.cornerRadius = GlassMetrics.composerButton / 2
        layer.cornerCurve = .continuous
        setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        NSLayoutConstraint.activate([
            label.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 14),
            label.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -14),
            label.centerYAnchor.constraint(equalTo: centerYAnchor),
            heightAnchor.constraint(equalToConstant: GlassMetrics.composerButton),
        ])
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

    func show(_ next: ComposerPillParts, enabled: Bool) {
        parts = next
        isEnabled = enabled
        alpha = enabled ? 1 : 0.5
        accessibilityLabel = "Model \(next.title)"
        recolor()
    }

    private func recolor() {
        backgroundColor = ComposerPill.fill

        let font = R4Font.ui(15, .medium, style: .subheadline)
        let text = NSMutableAttributedString(string: parts.name, attributes: [.font: font, .foregroundColor: UIColor.r4(\.text)])

        if let effort = parts.effort {
            text.append(NSAttributedString(string: " \(effort)", attributes: [.font: font, .foregroundColor: UIColor.r4(\.muted)]))
        }

        label.attributedText = text
    }
}
