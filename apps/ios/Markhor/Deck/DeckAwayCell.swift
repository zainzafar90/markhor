import UIKit

final class DeckAwayCell: UICollectionViewCell {
    private let title = UILabel()
    private let detail = UILabel()
    let catchUp = UIButton(type: .system)
    private let panel = UIView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        panel.layer.cornerRadius = 10
        panel.layer.borderWidth = 1
        title.font = R4Font.ui(15, .semibold, style: .subheadline)
        detail.font = R4Font.mono(12, .regular, style: .footnote)
        catchUp.setTitle("Catch up", for: .normal)
        catchUp.titleLabel?.font = R4Font.ui(15, .semibold, style: .subheadline)
        catchUp.layer.cornerRadius = 8
        catchUp.layer.borderWidth = 1
        catchUp.contentEdgeInsets = UIEdgeInsets(top: 8, left: 14, bottom: 8, right: 14)
        catchUp.accessibilityIdentifier = "catch-up"
        catchUp.setContentHuggingPriority(.required, for: .horizontal)

        let text = UIStackView(arrangedSubviews: [title, detail])
        text.axis = .vertical
        text.spacing = 2

        let stack = UIStackView(arrangedSubviews: [text, catchUp])
        stack.spacing = 12
        stack.alignment = .center
        stack.translatesAutoresizingMaskIntoConstraints = false
        panel.translatesAutoresizingMaskIntoConstraints = false
        panel.addSubview(stack)
        contentView.addSubview(panel)

        NSLayoutConstraint.activate([
            panel.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 16),
            panel.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -16),
            panel.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 6),
            panel.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -6),
            stack.leadingAnchor.constraint(equalTo: panel.leadingAnchor, constant: 14),
            stack.trailingAnchor.constraint(equalTo: panel.trailingAnchor, constant: -10),
            stack.topAnchor.constraint(equalTo: panel.topAnchor, constant: 10),
            stack.bottomAnchor.constraint(equalTo: panel.bottomAnchor, constant: -10),
        ])
        paint()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: DeckAwayCell, _) in cell.paint() }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        TapArea.hit(super.hitTest(point, with: event), at: point, in: self, among: TapArea.controls(in: self))
    }

    /* layer colours do not follow dynamic colours by themselves */
    private func paint() {
        panel.backgroundColor = .r4(\.panel)
        panel.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        catchUp.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        catchUp.tintColor = .r4(\.text)
        title.textColor = .r4(\.text)
        detail.textColor = .r4(\.muted)
    }

    func configure(_ away: AwaySummary, onCatchUp: @escaping () -> Void) {
        title.text = AwayText.row(away)
        detail.text = AwayText.detail(away)
        catchUp.removeTarget(nil, action: nil, for: .touchUpInside)
        catchUp.addAction(UIAction { _ in onCatchUp() }, for: .touchUpInside)
        accessibilityLabel = "\(AwayText.row(away)). \(AwayText.detail(away))"
        paint()
    }
}
