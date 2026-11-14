/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

/* flat row: ring, title, muted line, machine, unread dot */
final class DeckCardCell: UICollectionViewCell {
    static let ringDiameter: CGFloat = 20

    private let ring = StatusRingView(diameter: DeckCardCell.ringDiameter)
    private let title = UILabel()
    private let line = UILabel()
    private let machine = DeckMachineButton()
    private let unread = UIView()
    private var isOpen = false

    override init(frame: CGRect) {
        super.init(frame: frame)
        build()
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: DeckCardCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { applyTheme() }
    }

    func configure(_ card: InboxCard, shelved: Bool, nowMs: Int64, open: Bool = false, machineTint: UIColor) {
        isOpen = open
        title.text = card.title
        title.font = R4Font.ui(17, card.unread ? .semibold : .regular, style: .body)

        let tasks = Int(card.backgroundTasks)
        let shown = ChatBackgroundRules.markStatus(card.status, tasks: tasks)

        ring.configure(status: shown, steps: (card.stepsDone, card.stepsTotal), shelved: shelved && tasks == 0)
        line.attributedText = Self.secondLine(DeckRowText.line(for: card, shelved: shelved, nowMs: nowMs))
        machine.configure(serverName: card.serverName, tint: machineTint)
        unread.isHidden = !card.unread
        contentView.alpha = shelved ? 0.7 : 1
        accessibilityLabel = DeckCardSpeech.label(for: card) + (card.unread ? ", unread" : "")
        accessibilityTraits = .button
        isAccessibilityElement = true
        applyTheme()
    }

    static func secondLine(_ value: DeckRowLine) -> NSAttributedString {
        let font = R4Font.ui(15, .regular, style: .subheadline)
        let text = NSMutableAttributedString()

        if let lead = value.lead {
            text.append(NSAttributedString(string: lead, attributes: [.font: font, .foregroundColor: tone(value.tone)]))

            if !value.rest.isEmpty {
                text.append(NSAttributedString(string: " \u{00B7} ", attributes: [.font: font, .foregroundColor: UIColor.r4(\.faint)]))
            }
        }

        text.append(NSAttributedString(string: value.rest, attributes: [.font: font, .foregroundColor: UIColor.r4(\.muted)]))

        return text
    }

    private static func tone(_ tone: DeckRowTone) -> UIColor {
        switch tone {
        case .attention: .r4(\.needsYou)
        case .failed: .r4(\.failed)
        case .quiet: .r4(\.muted)
        }
    }

    private func build() {
        title.lineBreakMode = .byTruncatingTail
        title.maximumContentSizeCategory = .accessibilityMedium
        line.lineBreakMode = .byTruncatingTail
        line.maximumContentSizeCategory = .accessibilityMedium
        line.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        unread.layer.cornerRadius = 4
        unread.widthAnchor.constraint(equalToConstant: 8).isActive = true
        unread.heightAnchor.constraint(equalToConstant: 8).isActive = true

        let sub = UIStackView(arrangedSubviews: [line, machine, UIView()])

        sub.spacing = 4
        sub.alignment = .center

        let text = UIStackView(arrangedSubviews: [title, sub])

        text.axis = .vertical
        text.spacing = 2

        let row = UIStackView(arrangedSubviews: [ring, text, unread])

        row.spacing = 16
        row.alignment = .center
        row.pin(to: contentView, top: 14, bottom: 14, side: 20)
        row.setCustomSpacing(12, after: text)
        text.setContentHuggingPriority(UILayoutPriority(1), for: .horizontal)
        ring.setContentHuggingPriority(.required, for: .horizontal)
        ring.setContentCompressionResistancePriority(.required, for: .horizontal)
        unread.setContentHuggingPriority(.required, for: .horizontal)
        sub.arrangedSubviews[2].setContentHuggingPriority(UILayoutPriority(1), for: .horizontal)
    }

    private func applyTheme() {
        contentView.backgroundColor = isHighlighted ? .r4(\.raised) : (isOpen ? UIColor.r4(\.raised).withAlphaComponent(0.6) : .clear)
        title.textColor = .r4(\.text)
        unread.backgroundColor = .r4(\.accent)
    }
}
