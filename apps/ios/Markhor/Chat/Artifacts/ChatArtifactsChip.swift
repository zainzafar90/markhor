import UIKit

/* quiet pill above the composer; hidden at zero */
final class ChatArtifactsChip: UIControl {
    private let pill = UIView()
    private let label = UILabel()
    private let icon = UIImageView(image: UIImage(systemName: "square.stack.3d.up"))

    init() {
        super.init(frame: .zero)
        isHidden = true
        isAccessibilityElement = true
        accessibilityTraits = .button
        label.font = R4Font.ui(13, .medium, style: .footnote)
        icon.preferredSymbolConfiguration = UIImage.SymbolConfiguration(pointSize: 12, weight: .medium)
        icon.setContentHuggingPriority(.required, for: .horizontal)
        pill.isUserInteractionEnabled = false
        pill.layer.borderWidth = 1 / UIScreen.main.scale
        pill.layer.cornerRadius = R4Theme.radii.chip

        let row = UIStackView(arrangedSubviews: [icon, label])

        row.spacing = 6
        row.alignment = .center
        row.pin(to: pill, top: 7, bottom: 7, side: 11)
        pill.translatesAutoresizingMaskIntoConstraints = false
        addSubview(pill)
        NSLayoutConstraint.activate([
            pill.topAnchor.constraint(equalTo: topAnchor),
            pill.bottomAnchor.constraint(equalTo: bottomAnchor),
            pill.leadingAnchor.constraint(equalTo: leadingAnchor),
        ])
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chip: ChatArtifactsChip, _) in
            chip.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /* only the label changes while the count does */
    func show(count: Int) {
        isHidden = count < 1
        label.text = ChatArtifactsRules.chipTitle(count: count)
        accessibilityLabel = ChatArtifactsRules.chipLabel(count: count)
    }

    override var isHighlighted: Bool {
        didSet { pill.alpha = isHighlighted ? 0.55 : 1 }
    }

    override func point(inside point: CGPoint, with event: UIEvent?) -> Bool {
        ChatArtifactsRules.hitFrame(pill.frame).contains(point)
    }

    private func recolor() {
        label.textColor = .r4(\.muted)
        icon.tintColor = .r4(\.muted)
        pill.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
    }
}
