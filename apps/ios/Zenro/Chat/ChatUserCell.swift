import UIKit

final class ChatUserCell: UICollectionViewCell {
    private let bubble = UIView()
    private let text = UILabel()
    private let chips = UIStackView()
    private let state = UIButton(type: .system)
    private let column = UIStackView()
    private var commandId: String?
    private var retry: ((String) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        bubble.layer.borderWidth = 1 / UIScreen.main.scale
        text.numberOfLines = 0
        text.font = R4Font.ui(16, .regular)
        chips.axis = .vertical
        chips.alignment = .leading
        chips.spacing = 6
        state.titleLabel?.font = R4Font.ui(12, .regular, style: .caption1)
        state.contentHorizontalAlignment = .trailing
        state.addAction(UIAction { [weak self] _ in self?.retryTapped() }, for: .touchUpInside)
        buildLayout()
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatUserCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ row: ChatRow, actions: ChatRowActions) {
        guard case .user(let body, let attachments, let sendState, let command, _) = row.body else {
            return
        }

        commandId = command
        retry = actions.retry
        text.text = body
        text.isHidden = body.isEmpty
        chips.arrangedSubviews.forEach { $0.removeFromSuperview() }
        attachments.forEach { chips.addArrangedSubview(ChatAttachmentChip(name: $0.name, isImage: $0.isImage)) }
        chips.isHidden = attachments.isEmpty
        configureState(sendState)
    }

    private func configureState(_ value: SendState) {
        let label = ChatSendStateText.label(value)

        state.isHidden = label == nil
        state.setTitle(label, for: .normal)
        state.isEnabled = value == .failed
        state.setTitleColor(value == .failed ? .r4(\.failed) : .r4(\.faint), for: .normal)
    }

    private func retryTapped() {
        guard let commandId else {
            return
        }

        retry?(commandId)
    }

    private func buildLayout() {
        let inner = UIStackView(arrangedSubviews: [chips, text])

        inner.axis = .vertical
        inner.spacing = 8
        inner.translatesAutoresizingMaskIntoConstraints = false
        bubble.addSubview(inner)
        column.axis = .vertical
        column.alignment = .trailing
        column.spacing = 2
        column.addArrangedSubview(bubble)
        column.addArrangedSubview(state)
        column.pin(to: contentView, top: 6, bottom: 6)
        NSLayoutConstraint.activate([
            inner.topAnchor.constraint(equalTo: bubble.topAnchor, constant: 10),
            inner.bottomAnchor.constraint(equalTo: bubble.bottomAnchor, constant: -10),
            inner.leadingAnchor.constraint(equalTo: bubble.leadingAnchor, constant: 14),
            inner.trailingAnchor.constraint(equalTo: bubble.trailingAnchor, constant: -14),
            bubble.widthAnchor.constraint(lessThanOrEqualTo: contentView.widthAnchor, multiplier: 0.86),
        ])
    }

    private func applyTheme() {
        bubble.layer.cornerRadius = R4Theme.radii.card
        bubble.backgroundColor = .r4(\.raised)
        bubble.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        text.textColor = .r4(\.text)
    }
}

enum ChatSendStateText {
    static func label(_ state: SendState) -> String? {
        switch state {
        case .sending: "Sending"
        case .queued: "Queued"
        case .steering: "Steering"
        case .failed: "Not sent. Tap to retry"
        case .sent: nil
        }
    }
}
