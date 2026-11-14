import UIKit

final class ChatReasoningCell: UICollectionViewCell {
    private let head = ChatStepHeadView()
    private let detail = ChatTextBlockView()
    private var key = ""
    private var toggle: ((String) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)

        let column = UIStackView(arrangedSubviews: [head, detail])

        column.axis = .vertical
        column.spacing = 2
        column.pin(to: contentView, top: 2, bottom: 2)
        head.addTarget(self, action: #selector(tapped), for: .touchUpInside)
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
        head.show(
            icon: .reasoning, working: false, text: summary.isEmpty ? "Reasoning" : summary,
            failed: false, open: expanded
        )
        head.accessibilityLabel = [
            "Reasoning", summary.isEmpty ? nil : summary, expanded ? "expanded" : "collapsed",
        ].compactMap { $0 }.joined(separator: ", ")
        detail.isHidden = !expanded
        detail.show(ChatRichText.inline([plain(text)], style: .reasoning))
    }

    private func plain(_ text: String) -> InlineSpan {
        InlineSpan(text: text, bold: false, italic: false, strike: false, code: false, link: nil)
    }

    @objc private func tapped() {
        toggle?(key)
    }
}
