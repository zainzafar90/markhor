import UIKit

final class ChatToolGroupCell: UICollectionViewCell {
    private let panel = UIView()
    private let chevron = UIImageView()
    private let title = UILabel()
    private let mark = UILabel()
    private let head = UIControl()
    private let lines = UIStackView()
    private var tools: [ToolLine] = []
    private var key = ""
    private var open: ((ToolLine) -> Void)?
    private var toggle: ((String) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        panel.layer.borderWidth = 1 / UIScreen.main.scale
        chevron.setContentHuggingPriority(.required, for: .horizontal)
        title.font = R4Font.ui(14, .regular, style: .subheadline)
        title.numberOfLines = 1
        title.lineBreakMode = .byTruncatingTail
        mark.font = R4Font.mono(14, .regular, style: .subheadline)
        mark.setContentHuggingPriority(.required, for: .horizontal)
        mark.setContentCompressionResistancePriority(.required, for: .horizontal)
        lines.axis = .vertical
        buildLayout()
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatToolGroupCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    private func buildLayout() {
        let row = UIStackView(arrangedSubviews: [chevron, title, mark])

        row.spacing = 6
        row.alignment = .center
        row.isUserInteractionEnabled = false
        row.pin(to: head, top: 4, bottom: 4, side: 0)
        chevron.widthAnchor.constraint(equalToConstant: 14).isActive = true
        chevron.heightAnchor.constraint(equalToConstant: 14).isActive = true
        head.addTarget(self, action: #selector(tapped), for: .touchUpInside)
        lines.pin(to: panel, top: 4, bottom: 4, side: 12)

        let column = UIStackView(arrangedSubviews: [head, panel])

        column.axis = .vertical
        column.spacing = 4
        column.pin(to: contentView, top: 4, bottom: 4)
    }

    func configure(_ row: ChatRow, expanded: Bool, actions: ChatRowActions) {
        guard case .toolGroup(let heading, let items, _) = row.body else {
            return
        }

        let summary = ChatToolGroupRules.summary(heading: heading, items: items)

        key = row.key
        open = actions.tool
        toggle = actions.toggleToolGroup
        tools = items
        title.text = [summary.heading, expanded ? nil : summary.current].compactMap { $0 }.joined(separator: "  ")
        mark.text = summary.failed && !expanded ? "\u{00D7}" : nil
        chevron.image = (expanded ? LucideIcon.chevronDown : LucideIcon.chevronRight).image
        panel.isHidden = !expanded
        head.isAccessibilityElement = true
        head.accessibilityTraits = .button
        head.accessibilityLabel = summary.accessibleLabel(open: expanded)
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

    private func applyTheme() {
        panel.layer.cornerRadius = R4Theme.radii.card
        panel.backgroundColor = .r4(\.panel)
        panel.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        title.textColor = .r4(\.muted)
        chevron.tintColor = .r4(\.faint)
        mark.textColor = .r4(\.failed)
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
