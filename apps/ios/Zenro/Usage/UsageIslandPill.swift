import UIKit

/* flat black pill in every theme: mark, percent, reset */
final class UsageIslandPill: UIControl {
    private let mark = AgentMarkView(size: 14)
    private let percent = UILabel()
    private let reset = UILabel()

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = .black
        layer.cornerRadius = 15
        layer.borderWidth = 1
        layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        percent.font = R4Font.mono(13, .medium, style: .footnote)
        reset.font = R4Font.mono(12, .regular, style: .footnote)
        reset.textColor = UIColor(white: 1, alpha: 0.6)

        let stack = UIStackView(arrangedSubviews: [mark, percent, reset])
        stack.spacing = 6
        stack.alignment = .center
        stack.isUserInteractionEnabled = false
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)

        NSLayoutConstraint.activate([
            heightAnchor.constraint(equalToConstant: 30),
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 11),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -12),
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
        ])
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (pill: UsageIslandPill, _) in
            pill.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: pill.traitCollection).cgColor
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.7 : 1 }
    }

    func configure(_ island: UsageIsland?) {
        isHidden = island == nil

        guard let limit = island?.primary else {
            return
        }

        mark.configure(limit.agent, tint: .white)
        percent.text = "\(limit.percent)%"
        percent.textColor = Self.tone(limit.level)
        reset.text = limit.resetText
        accessibilityLabel = "\(limit.label), \(limit.percent) percent, resets in \(limit.resetText)"
        accessibilityTraits = .button
    }

    static func tone(_ level: LimitLevel) -> UIColor {
        switch level {
        case .ok: .white
        case .warning: UIColor(hex: R4.night.needsYou)
        case .critical: UIColor(hex: R4.night.failed)
        }
    }
}
