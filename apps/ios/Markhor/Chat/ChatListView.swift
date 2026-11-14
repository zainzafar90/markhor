import UIKit

/* every item child renders through the block stack */
final class ChatListView: UIStackView {
    var onLink: ((URL) -> Void)?
    var style: ChatRichStyle = .body
    private var shown: Shown?

    private struct Shown: Equatable {
        let ordered: Bool
        let start: UInt64?
        let items: [ListItem]
    }

    init() {
        super.init(frame: .zero)
        axis = .vertical
        spacing = 6
    }

    required init(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(ordered: Bool, start: UInt64?, items: [ListItem]) {
        let next = Shown(ordered: ordered, start: start, items: items)

        guard next != shown else {
            return
        }

        shown = next
        arrangedSubviews.dropFirst(items.count).forEach {
            removeArrangedSubview($0)
            $0.removeFromSuperview()
        }

        for (offset, item) in items.enumerated() {
            let row = offset < arrangedSubviews.count ? arrangedSubviews[offset] as? ChatListRow : nil
            let target = row ?? makeRow()

            target.show(marker: Self.marker(ordered, start, offset, item), blocks: item.blocks)
        }
    }

    static func marker(_ ordered: Bool, _ start: UInt64?, _ offset: Int, _ item: ListItem) -> String {
        if let checked = item.checked {
            return checked ? "\u{2611}" : "\u{2610}"
        }

        return ordered ? "\((start ?? 1) + UInt64(offset))." : "\u{2022}"
    }

    private func makeRow() -> ChatListRow {
        let row = ChatListRow(style: style) { [weak self] in self?.onLink?($0) }

        addArrangedSubview(row)

        return row
    }
}

final class ChatListRow: UIStackView {
    let marker = UILabel()
    let content = ChatBlockStackView()
    private let style: ChatRichStyle

    init(style: ChatRichStyle, onLink: @escaping (URL) -> Void) {
        self.style = style
        super.init(frame: .zero)
        axis = .horizontal
        alignment = .top
        spacing = 6
        marker.setContentHuggingPriority(.required, for: .horizontal)
        marker.setContentCompressionResistancePriority(.required, for: .horizontal)
        marker.widthAnchor.constraint(greaterThanOrEqualToConstant: 16).isActive = true
        content.style = style
        content.spacing = 6
        content.onLink = onLink
        addArrangedSubview(marker)
        addArrangedSubview(content)
    }

    required init(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /* same line height as the item text */
    static func markerText(_ text: String, _ style: ChatRichStyle) -> NSAttributedString {
        NSAttributedString(string: text, attributes: [
            .font: style.font,
            .foregroundColor: UIColor.r4(\.muted),
            .paragraphStyle: style.paragraph(),
        ])
    }

    func show(marker text: String, blocks: [RichBlock]) {
        marker.attributedText = Self.markerText(text, style)
        content.show(blocks)
    }
}
