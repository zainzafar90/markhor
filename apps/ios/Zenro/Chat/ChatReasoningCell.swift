import UIKit

final class ChatReasoningCell: UICollectionViewCell {
    private let chevron = UIImageView()
    private let title = UILabel()
    private let detail = ChatTextBlockView()
    private var key = ""
    private var toggle: ((String) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        chevron.tintColor = .r4(\.faint)
        chevron.setContentHuggingPriority(.required, for: .horizontal)
        title.font = R4Font.ui(14, .regular, style: .subheadline)
        title.textColor = .r4(\.muted)

        let head = UIStackView(arrangedSubviews: [chevron, title])
        let column = UIStackView(arrangedSubviews: [head, detail])

        head.spacing = 6
        head.alignment = .center
        column.axis = .vertical
        column.spacing = 6
        column.pin(to: contentView, top: 4, bottom: 4)
        chevron.widthAnchor.constraint(equalToConstant: 14).isActive = true
        chevron.heightAnchor.constraint(equalToConstant: 14).isActive = true
        addGestureRecognizer(UITapGestureRecognizer(target: self, action: #selector(tapped)))
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatReasoningCell, _) in
            cell.title.textColor = .r4(\.muted)
            cell.chevron.tintColor = .r4(\.faint)
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ row: ChatRow, expanded: Bool, actions: ChatRowActions) {
        guard case .reasoning(let summary, let text) = row.body else {
            return
        }

        key = row.key
        toggle = actions.toggleReasoning
        title.text = summary.isEmpty ? "Reasoning" : summary
        title.numberOfLines = expanded ? 0 : 1
        chevron.image = (expanded ? LucideIcon.chevronDown : LucideIcon.chevronRight).image
        detail.isHidden = !expanded
        detail.show(ChatRichText.inline([plain(text)], style: .reasoning))
        isAccessibilityElement = true
        accessibilityLabel = "Reasoning. \(summary)"
        accessibilityTraits = .button
    }

    private func plain(_ text: String) -> InlineSpan {
        InlineSpan(text: text, bold: false, italic: false, strike: false, code: false, link: nil)
    }

    @objc private func tapped() {
        toggle?(key)
    }
}
