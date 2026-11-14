import UIKit

final class ChatToolGroupCell: UICollectionViewCell {
    private let head = ChatStepHeadView()
    private let lines = UIStackView()
    private var tools: [ToolLine] = []
    private var key = ""
    private var open: ((ToolLine) -> Void)?
    private var toggle: ((String) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        lines.axis = .vertical
        lines.isLayoutMarginsRelativeArrangement = true
        lines.directionalLayoutMargins = NSDirectionalEdgeInsets(top: 0, leading: 22, bottom: 4, trailing: 0)
        head.addTarget(self, action: #selector(tapped), for: .touchUpInside)

        let column = UIStackView(arrangedSubviews: [head, lines])

        column.axis = .vertical
        column.pin(to: contentView, top: 2, bottom: 2)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ row: ChatRow, expanded: Bool, actions: ChatRowActions) {
        guard case .toolGroup(let heading, let items, _, let images) = row.body else {
            return
        }

        let summary = ChatToolGroupRules.summary(heading: heading, items: items)
        let text = [summary.heading, expanded ? nil : summary.current].compactMap { $0 }.joined(separator: " \u{00B7} ")

        key = row.key
        open = actions.tool
        toggle = actions.toggleToolGroup
        tools = items
        head.show(icon: summary.icon, working: summary.working && !expanded, text: text, failed: summary.failed, open: expanded,
                  lines: items.count == 1 ? .one : .two)
        head.showImages(expanded && items.count > 1 ? StepImages(shown: [], more: 0) : images, actions: actions)
        head.accessibilityLabel = summary.accessibleLabel(open: expanded)
        lines.isHidden = !expanded
        lines.arrangedSubviews.forEach { $0.removeFromSuperview() }

        if expanded {
            showLines(items)
        }
    }

    private func showLines(_ items: [ToolLine]) {
        for (index, tool) in items.enumerated() {
            let line = ChatToolLineView(tool: tool)

            line.tag = index
            line.addTarget(self, action: #selector(lineTapped(_:)), for: .touchUpInside)
            lines.addArrangedSubview(line)
        }
    }

    @objc private func tapped() {
        toggle?(key)
    }

    @objc private func lineTapped(_ line: UIControl) {
        guard tools.indices.contains(line.tag) else {
            return
        }

        open?(tools[line.tag])
    }
}

final class ChatToolLineView: UIControl {
    init(tool: ToolLine) {
        super.init(frame: .zero)
        let name = UILabel()
        let summary = UILabel()
        let mark = UILabel()

        name.text = tool.name
        name.font = R4Font.mono(13, .medium, style: .footnote)
        name.textColor = .r4(\.text)
        name.setContentCompressionResistancePriority(.required, for: .horizontal)
        name.setContentHuggingPriority(.required, for: .horizontal)
        mark.setContentHuggingPriority(.required, for: .horizontal)
        summary.text = tool.summary
        summary.font = R4Font.mono(13, .regular, style: .footnote)
        summary.textColor = .r4(\.muted)
        summary.lineBreakMode = .byTruncatingMiddle
        mark.font = R4Font.mono(13, .regular, style: .footnote)
        (mark.text, mark.textColor) = Self.glyph(tool.status)

        let row = UIStackView(arrangedSubviews: [mark, name, summary])

        row.spacing = 8
        row.isUserInteractionEnabled = false
        row.pin(to: self, top: 6, bottom: 6, side: 0)
        heightAnchor.constraint(greaterThanOrEqualToConstant: 32).isActive = true
        accessibilityLabel = "\(tool.name) \(tool.summary)"
        accessibilityTraits = .button
        isAccessibilityElement = true
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.55 : 1 }
    }

    private static func glyph(_ status: ToolStatus) -> (String, UIColor) {
        switch status {
        case .running: ("\u{2022}", .r4(\.working))
        case .done: ("\u{2713}", .r4(\.done))
        case .failed: ("\u{00D7}", .r4(\.failed))
        }
    }
}
