import UIKit

/* model name in text, effort muted */
final class ComposerModelChip: UIControl {
    let nameLabel = UILabel()
    let effortLabel = UILabel()
    private var parts = ComposerPillParts(name: "", effort: nil)

    init() {
        super.init(frame: .zero)
        for label in [nameLabel, effortLabel] {
            label.adjustsFontForContentSizeCategory = true
            label.maximumContentSizeCategory = .extraExtraExtraLarge
        }

        nameLabel.lineBreakMode = .byTruncatingTail
        nameLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        effortLabel.setContentCompressionResistancePriority(.required, for: .horizontal)
        effortLabel.setContentHuggingPriority(.required, for: .horizontal)

        let row = UIStackView(arrangedSubviews: [nameLabel, effortLabel])
        row.spacing = 4
        row.isUserInteractionEnabled = false
        row.translatesAutoresizingMaskIntoConstraints = false
        addSubview(row)
        layer.cornerRadius = GlassMetrics.composerButton / 2
        layer.cornerCurve = .continuous
        setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        NSLayoutConstraint.activate([
            row.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 14),
            row.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -14),
            row.centerYAnchor.constraint(equalTo: centerYAnchor),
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

        nameLabel.font = font
        nameLabel.textColor = UIColor.r4(\.text)
        nameLabel.text = parts.name
        effortLabel.font = font
        effortLabel.textColor = UIColor.r4(\.muted)
        effortLabel.text = parts.effort
        effortLabel.isHidden = parts.effort == nil
    }
}
