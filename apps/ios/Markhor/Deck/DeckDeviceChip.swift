import UIKit

enum DeckDeviceTone: Equatable {
    case online
    case connecting
    case offline

    static func of(_ state: ConnectionState) -> DeckDeviceTone {
        switch state {
        case .connected: .online
        case .connecting, .reconnecting: .connecting
        case .offline, .suspended, .unpaired: .offline
        }
    }

    var color: UIColor {
        switch self {
        case .online: .r4(\.done)
        case .connecting: .r4(\.needsYou)
        case .offline: .r4(\.faint)
        }
    }
}

/* one machine: icon with a status dot, then its name */
final class DeckDeviceChip: UIControl {
    private let icon = UIImageView()
    private let dot = UIView()
    private let label = UILabel()
    private var selectedChip = false

    init(name: String, icon image: LucideIcon, tone: DeckDeviceTone?, selected: Bool) {
        super.init(frame: .zero)
        selectedChip = selected
        icon.image = image.image(size: 20)
        icon.contentMode = .center
        label.text = name
        label.font = R4Font.ui(16, .regular, style: .callout)
        label.maximumContentSizeCategory = .extraExtraExtraLarge
        label.lineBreakMode = .byTruncatingTail
        label.isUserInteractionEnabled = false
        dot.layer.cornerRadius = 4
        dot.isHidden = tone == nil
        dot.backgroundColor = tone?.color
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.cornerCurve = .continuous

        let row = UIStackView(arrangedSubviews: [icon, label])

        row.spacing = 10
        row.alignment = .center
        row.isUserInteractionEnabled = false
        row.pin(to: self, top: 0, bottom: 0, side: 16)
        icon.addSubview(dot)
        dot.frame = CGRect(x: 14, y: -1, width: 8, height: 8)
        heightAnchor.constraint(equalToConstant: GlassMetrics.pieceHeight).isActive = true
        widthAnchor.constraint(lessThanOrEqualToConstant: 240).isActive = true
        accessibilityTraits = selected ? [.button, .selected] : .button
        accessibilityLabel = name
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chip: DeckDeviceChip, _) in
            chip.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        layer.cornerRadius = bounds.height / 2
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.55 : 1 }
    }

    private func recolor() {
        label.textColor = .r4(\.text)
        icon.tintColor = .r4(\.text)
        layer.borderColor = UIColor.r4(selectedChip ? \.accent : \.strongLine).resolvedColor(with: traitCollection).cgColor
    }
}
