import UIKit

final class ChatAskCell: UICollectionViewCell {
    private let panel = UIView()
    private let icon = UIImageView()
    private let title = UILabel()
    private let detail = UILabel()
    private let state = UILabel()
    private var row: ChatRow?
    private var open: ((ChatRow) -> Void)?
    private var updating: () -> Bool = { false }

    override init(frame: CGRect) {
        super.init(frame: frame)
        panel.layer.borderWidth = 1 / UIScreen.main.scale
        title.font = R4Font.ui(15, .medium)
        title.numberOfLines = 2
        detail.font = R4Font.mono(13, .regular, style: .footnote)
        detail.numberOfLines = 2
        state.font = R4Font.ui(13, .medium, style: .footnote)
        icon.contentMode = .scaleAspectFit
        icon.widthAnchor.constraint(equalToConstant: 18).isActive = true

        let text = UIStackView(arrangedSubviews: [title, detail, state])
        let body = UIStackView(arrangedSubviews: [icon, text])

        text.axis = .vertical
        text.spacing = 3
        body.spacing = 12
        body.alignment = .top
        body.pin(to: panel, top: 12, bottom: 12, side: 14)
        panel.pin(to: contentView, top: 6, bottom: 6)
        addGestureRecognizer(UITapGestureRecognizer(target: self, action: #selector(tapped)))
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatAskCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ row: ChatRow, actions: ChatRowActions) {
        self.row = row
        open = actions.ask
        updating = actions.updating

        switch row.body {
        case .approval(_, _, let tool, let summary, let ask, _):
            show(icon: .shieldAlert, title: "Allow \(tool)?", detail: summary, ask: ask)
        case .question(_, _, let headline, _, let ask):
            show(icon: .help, title: headline, detail: "", ask: ask)
        default:
            break
        }
    }

    private func show(icon glyph: LucideIcon, title text: String, detail line: String, ask: AskState) {
        icon.image = glyph.image
        title.text = text
        detail.text = line
        detail.isHidden = line.isEmpty
        let waiting = ask == .pending && updating()

        state.text = waiting ? "Updating\u{2026}" : Self.word(ask)
        state.textColor = ask == .pending && !waiting ? .r4(\.needsYou) : .r4(\.faint)
        isAccessibilityElement = true
        accessibilityLabel = "\(text). \(Self.word(ask))"
        accessibilityTraits = .button
    }

    @objc private func tapped() {
        guard let row else {
            return
        }

        open?(row)
    }

    private static func word(_ ask: AskState) -> String {
        switch ask {
        case .pending: "Needs you. Tap to review"
        case .allowed: "Allowed"
        case .denied: "Denied"
        case .answered: "Answered"
        case .skipped: "Skipped"
        case .expired: "Expired"
        }
    }

    private func applyTheme() {
        panel.layer.cornerRadius = R4Theme.radii.card
        panel.backgroundColor = .r4(\.card)
        panel.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        icon.tintColor = .r4(\.needsYou)
        title.textColor = .r4(\.text)
        detail.textColor = .r4(\.muted)
    }
}
