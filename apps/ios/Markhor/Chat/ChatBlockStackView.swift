import UIKit

/* reuses views by position; streaming rewrites tail */
final class ChatBlockStackView: UIStackView {
    var onLink: ((URL) -> Void)?
    var style: ChatRichStyle = .body
    private var shown: [RichBlock] = []
    private var shownSize = ChatTextSize.current

    init() {
        super.init(frame: .zero)
        axis = .vertical
        spacing = 10
    }

    required init(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ blocks: [RichBlock]) {
        guard blocks != shown || shownSize != ChatTextSize.current else {
            return
        }

        /* cached lists and tables keep old font sizes */
        if shownSize != ChatTextSize.current {
            replaceTail(from: 0)
        }

        shown = blocks
        shownSize = ChatTextSize.current

        for (index, block) in blocks.enumerated() {
            if index < arrangedSubviews.count, fits(arrangedSubviews[index], block) {
                fill(arrangedSubviews[index], block)
                continue
            }

            replaceTail(from: index)
            addArrangedSubview(make(block))
        }

        arrangedSubviews.dropFirst(blocks.count).forEach(drop)
    }

    private func replaceTail(from index: Int) {
        arrangedSubviews.dropFirst(index).forEach(drop)
    }

    private func drop(_ view: UIView) {
        removeArrangedSubview(view)
        view.removeFromSuperview()
    }

    private func make(_ block: RichBlock) -> UIView {
        let view: UIView

        switch block {
        case .paragraph, .heading:
            let text = ChatTextBlockView()
            text.onLink = { [weak self] in self?.onLink?($0) }
            view = text
        case .list:
            let list = ChatListView()
            list.style = style
            list.onLink = { [weak self] in self?.onLink?($0) }
            view = list
        case .code: view = ChatCodeBlockView()
        case .table: view = ChatTableBlockView()
        case .quote: view = ChatQuoteView(style: style, onLink: { [weak self] in self?.onLink?($0) })
        case .rule: view = ChatRuleView()
        }

        fill(view, block)
        return view
    }

    private func fits(_ view: UIView, _ block: RichBlock) -> Bool {
        switch block {
        case .paragraph, .heading: view is ChatTextBlockView
        case .list: view is ChatListView
        case .code: view is ChatCodeBlockView
        case .table: view is ChatTableBlockView
        case .quote: view is ChatQuoteView
        case .rule: view is ChatRuleView
        }
    }

    private func fill(_ view: UIView, _ block: RichBlock) {
        switch (view, block) {
        case (let text as ChatTextBlockView, .paragraph(let spans)):
            text.show(ChatRichText.inline(spans, style: style))
        case (let text as ChatTextBlockView, .heading(let level, let spans)):
            text.show(ChatRichText.inline(spans, style: .heading(level: level)))
        case (let list as ChatListView, .list(let ordered, let start, let items)):
            list.show(ordered: ordered, start: start, items: items)
        case (let code as ChatCodeBlockView, .code(let language, let text)):
            code.show(text, language: language)
        case (let table as ChatTableBlockView, .table):
            table.show(block)
        case (let quote as ChatQuoteView, .quote(let blocks)):
            quote.show(blocks)
        default:
            break
        }
    }
}

final class ChatQuoteView: UIView {
    private let bar = UIView()
    private let stack = ChatBlockStackView()

    init(style: ChatRichStyle, onLink: @escaping (URL) -> Void) {
        super.init(frame: .zero)
        stack.style = ChatRichStyle(size: style.size, color: .r4(\.muted), lineHeight: style.lineHeight)
        stack.onLink = onLink
        bar.backgroundColor = .r4(\.strongLine)
        bar.layer.cornerRadius = 1.5
        for subview in [bar, stack] {
            subview.translatesAutoresizingMaskIntoConstraints = false
            addSubview(subview)
        }

        NSLayoutConstraint.activate([
            bar.leadingAnchor.constraint(equalTo: leadingAnchor),
            bar.topAnchor.constraint(equalTo: topAnchor),
            bar.bottomAnchor.constraint(equalTo: bottomAnchor),
            bar.widthAnchor.constraint(equalToConstant: 3),
            stack.leadingAnchor.constraint(equalTo: bar.trailingAnchor, constant: 12),
            stack.topAnchor.constraint(equalTo: topAnchor),
            stack.bottomAnchor.constraint(equalTo: bottomAnchor),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor),
        ])
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatQuoteView, _) in
            view.bar.backgroundColor = .r4(\.strongLine)
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ blocks: [RichBlock]) {
        stack.show(blocks)
    }
}

final class ChatRuleView: UIView {
    init() {
        super.init(frame: .zero)
        backgroundColor = .r4(\.line)
        heightAnchor.constraint(equalToConstant: 1).isActive = true
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatRuleView, _) in
            view.backgroundColor = .r4(\.line)
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }
}
