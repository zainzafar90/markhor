import UIKit

/* columns are measured once so rows line up; the grid scrolls sideways */
final class ChatTableBlockView: UIView {
    private let scroll = UIScrollView()
    private let grid = UIStackView()
    private var shown: RichBlock?

    init() {
        super.init(frame: .zero)
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.masksToBounds = true
        grid.axis = .vertical
        grid.translatesAutoresizingMaskIntoConstraints = false
        scroll.showsHorizontalScrollIndicator = false
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.addSubview(grid)
        addSubview(scroll)
        NSLayoutConstraint.activate([
            scroll.topAnchor.constraint(equalTo: topAnchor),
            scroll.bottomAnchor.constraint(equalTo: bottomAnchor),
            scroll.leadingAnchor.constraint(equalTo: leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: trailingAnchor),
            scroll.heightAnchor.constraint(equalTo: scroll.contentLayoutGuide.heightAnchor),
            grid.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor),
            grid.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor),
            grid.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor),
            grid.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor),
            grid.widthAnchor.constraint(greaterThanOrEqualTo: scroll.frameLayoutGuide.widthAnchor),
        ])
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatTableBlockView, _) in
            view.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ block: RichBlock) {
        guard shown != block, case .table(let aligns, let header, let rows) = block else {
            return
        }

        shown = block
        grid.arrangedSubviews.forEach { $0.removeFromSuperview() }

        let table = [header] + rows
        let widths = columnWidths(table)

        for (index, cells) in table.enumerated() {
            grid.addArrangedSubview(rowView(cells, widths: widths, aligns: aligns, isHeader: index == 0))
        }
    }

    private func columnWidths(_ table: [[TableCell]]) -> [CGFloat] {
        let columns = table.map(\.count).max() ?? 0

        return (0..<columns).map { column in
            let widest = table.compactMap { $0.indices.contains(column) ? $0[column] : nil }.map(textWidth).max() ?? 0
            return min(max(widest + 20, 56), 240)
        }
    }

    private func textWidth(_ cell: TableCell) -> CGFloat {
        let text = ChatRichText.inline(cell.spans, style: Self.style(false))

        return ceil(text.boundingRect(
            with: CGSize(width: 1000, height: 40), options: .usesLineFragmentOrigin, context: nil
        ).width)
    }

    private func rowView(_ cells: [TableCell], widths: [CGFloat], aligns: [ColumnAlign], isHeader: Bool) -> UIView {
        let row = UIStackView()

        row.backgroundColor = isHeader ? .r4(\.raised) : .clear

        for (column, width) in widths.enumerated() {
            let label = UILabel()

            label.numberOfLines = 0
            label.attributedText = column < cells.count
                ? ChatRichText.inline(cells[column].spans, style: Self.style(isHeader)) : nil
            label.textAlignment = align(aligns.indices.contains(column) ? aligns[column] : .start)
            label.widthAnchor.constraint(equalToConstant: width).isActive = true
            row.addArrangedSubview(inset(label))
        }

        row.addArrangedSubview(UIView())
        return row
    }

    private func inset(_ label: UILabel) -> UIView {
        let box = UIView()

        label.translatesAutoresizingMaskIntoConstraints = false
        box.addSubview(label)
        NSLayoutConstraint.activate([
            label.topAnchor.constraint(equalTo: box.topAnchor, constant: 7),
            label.bottomAnchor.constraint(equalTo: box.bottomAnchor, constant: -7),
            label.leadingAnchor.constraint(equalTo: box.leadingAnchor, constant: 10),
            label.trailingAnchor.constraint(equalTo: box.trailingAnchor, constant: -10),
        ])
        return box
    }

    private func align(_ value: ColumnAlign) -> NSTextAlignment {
        switch value {
        case .start: .natural
        case .center: .center
        case .end: .right
        }
    }

    private static func style(_ isHeader: Bool) -> ChatRichStyle {
        ChatRichStyle(size: 14, weight: isHeader ? .semibold : .regular, lineHeight: 20)
    }

    private func applyTheme() {
        layer.cornerRadius = R4Theme.radii.chip
        layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        backgroundColor = .r4(\.panel)
    }
}
