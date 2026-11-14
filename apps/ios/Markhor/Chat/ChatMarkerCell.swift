import UIKit

/* markers: run end, notice, seams, next step */
final class ChatMarkerCell: UICollectionViewCell {
    private let left = UIView()
    private let right = UIView()
    private let label = UILabel()
    private var key = ""
    private var fork: ((String) -> Void)?
    private var sourceId: String?

    var forks: Bool {
        sourceId != nil
    }

    override init(frame: CGRect) {
        super.init(frame: frame)
        label.font = R4Font.ui(12, .medium, style: .caption1)
        label.numberOfLines = 0
        label.textAlignment = .center
        label.setContentCompressionResistancePriority(.required, for: .horizontal)
        for line in [left, right] {
            line.heightAnchor.constraint(equalToConstant: 1).isActive = true
        }

        let row = UIStackView(arrangedSubviews: [left, label, right])

        row.spacing = 10
        row.alignment = .center
        left.widthAnchor.constraint(equalTo: right.widthAnchor).isActive = true
        row.pin(to: contentView, top: 10, bottom: 10)
        addGestureRecognizer(UITapGestureRecognizer(target: self, action: #selector(tapped)))
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatMarkerCell, _) in
            cell.tint(cell.label.textColor)
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ row: ChatRow, actions: ChatRowActions) {
        sourceId = nil
        fork = actions.fork

        switch row.body {
        case .runEnd(let kind, let text): show(text, tone: Self.tone(kind), lines: true)
        case .notice(let text): show(text, tone: .r4(\.faint), lines: false)
        case .nextStep(let text): show("Suggested next step: \(text)", tone: .r4(\.muted), lines: false)
        case .compaction(let text), .agentSwitch(let text): show(text, tone: .r4(\.faint), lines: true)
        case .forkSeam(let source, let title):
            sourceId = source
            show("Forked from \(title)", tone: .r4(\.muted), lines: true)
        default: break
        }
    }

    private func show(_ text: String, tone: UIColor, lines: Bool) {
        label.text = text
        left.isHidden = !lines
        right.isHidden = !lines
        tint(tone)
    }

    private func tint(_ color: UIColor) {
        label.textColor = color
        left.backgroundColor = .r4(\.line)
        right.backgroundColor = .r4(\.line)
    }

    private static func tone(_ kind: RunEndKind) -> UIColor {
        switch kind {
        case .completed: .r4(\.done)
        case .failed: .r4(\.failed)
        case .stopped: .r4(\.faint)
        }
    }

    @objc private func tapped() {
        guard let sourceId else {
            return
        }

        fork?(sourceId)
    }
}
