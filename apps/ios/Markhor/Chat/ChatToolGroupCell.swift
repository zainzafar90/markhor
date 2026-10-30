import UIKit

final class ChatToolGroupCell: UICollectionViewCell {
    private let panel = UIView()
    private let title = UILabel()
    private let lines = UIStackView()
    private var tools: [ToolLine] = []
    private var open: ((ToolLine) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        panel.layer.borderWidth = 1 / UIScreen.main.scale
        title.font = R4Font.ui(13, .medium, style: .footnote)
        title.numberOfLines = 2
        lines.axis = .vertical

        let column = UIStackView(arrangedSubviews: [title, lines])

        column.axis = .vertical
        column.spacing = 4
        column.pin(to: panel, top: 10, bottom: 6, side: 12)
        panel.pin(to: contentView, top: 5, bottom: 5)
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatToolGroupCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ row: ChatRow, actions: ChatRowActions) {
        guard case .toolGroup(let heading, let items, _) = row.body else {
            return
        }

        open = actions.tool
        tools = items
        title.text = heading
        lines.arrangedSubviews.forEach { $0.removeFromSuperview() }

        for (index, tool) in items.enumerated() {
            let line = ChatToolLineView(tool: tool)

            line.tag = index
            line.addTarget(self, action: #selector(tapped(_:)), for: .touchUpInside)
            lines.addArrangedSubview(line)
        }
    }

    @objc private func tapped(_ line: UIControl) {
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
