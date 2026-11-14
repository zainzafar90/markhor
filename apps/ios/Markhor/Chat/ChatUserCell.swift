import UIKit

final class ChatUserCell: UICollectionViewCell {
    private let bubble = UIView()
    private let text = UILabel()
    private let chips = UIStackView()
    private let footer = UIStackView()
    private let notes = UIStackView()
    private let column = UIStackView()
    private var commandId: String?
    private var resolve: ((String, SendResolution) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        bubble.layer.borderWidth = 1 / UIScreen.main.scale
        text.numberOfLines = 0
        text.font = R4Font.ui(ChatRichStyle.body.size, .regular)
        chips.axis = .vertical
        chips.alignment = .leading
        chips.spacing = 6
        footer.spacing = 4
        footer.alignment = .center
        notes.axis = .vertical
        notes.alignment = .trailing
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
        guard case .user(let body, let attachments, let sendState, let command, let sentAt, let recovery, let agent) = row.body else {
            return
        }

        commandId = command
        resolve = actions.resolve
        text.font = R4Font.ui(ChatRichStyle.body.size * ChatTextSize.current.factor, .regular)
        text.text = body
        text.isHidden = body.isEmpty
        chips.arrangedSubviews.forEach { $0.removeFromSuperview() }
        attachments.forEach { chips.addArrangedSubview(chip($0, actions: actions)) }
        chips.isHidden = attachments.isEmpty
        text.accessibilityLabel = body.isEmpty ? nil : [ChatUserMeta.parts(agent: agent, sentAt: sentAt).speech, body].joined(separator: ". ")
        configureState(sendState)
        configureHeld(attachments, actions: actions)
        configureNotes(recovery)
    }

    private func chip(_ file: AttachmentView, actions: ChatRowActions) -> UIView {
        guard file.isImage else {
            return ChatAttachmentChip(name: file.name, isImage: false)
        }

        return ChatAttachmentThumb(file: file, actions: actions)
    }

    private func configureNotes(_ lines: [String]) {
        notes.arrangedSubviews.forEach { $0.removeFromSuperview() }
        notes.isHidden = lines.isEmpty
        lines.forEach { line in
            let label = caption(line, tone: .r4(\.faint))

            label.numberOfLines = 0
            label.textAlignment = .right
            notes.addArrangedSubview(label)
        }
    }

    private func configureState(_ value: SendState) {
        footer.arrangedSubviews.forEach { $0.removeFromSuperview() }

        let label = ChatSendStateText.label(value)

        footer.isHidden = label == nil && ChatSendStateText.actions(value).isEmpty
        footer.addArrangedSubview(caption(label ?? "", tone: value == .failed ? .r4(\.failed) : .r4(\.faint)))

        for action in ChatSendStateText.actions(value) {
            footer.addArrangedSubview(button(action))
        }
    }

    /* a send waiting on a failed image can be given up */
    private func configureHeld(_ files: [AttachmentView], actions: ChatRowActions) {
        let failed = files.contains { file in
            if case .failed = file.upload { return true }

            return false
        }

        guard failed, let id = commandId else {
            return
        }

        let discard = UIButton(type: .system)

        discard.setTitle("Discard", for: .normal)
        discard.titleLabel?.font = R4Font.ui(12, .medium, style: .caption1)
        discard.setTitleColor(.r4(\.text), for: .normal)
        discard.contentEdgeInsets = UIEdgeInsets(top: 8, left: 8, bottom: 8, right: 4)
        discard.addAction(UIAction { _ in actions.cancelWaiting(id) }, for: .touchUpInside)
        footer.isHidden = false
        footer.addArrangedSubview(caption("Upload failed.", tone: .r4(\.failed)))
        footer.addArrangedSubview(discard)
    }

    private func caption(_ text: String, tone: UIColor) -> UILabel {
        let label = UILabel()

        label.text = text
        label.font = R4Font.ui(12, .regular, style: .caption1)
        label.textColor = tone
        return label
    }

    private func button(_ action: SendResolution) -> UIButton {
        let button = UIButton(type: .system)

        button.setTitle(action.title, for: .normal)
        button.titleLabel?.font = R4Font.ui(12, .medium, style: .caption1)
        button.setTitleColor(.r4(\.text), for: .normal)
        button.contentEdgeInsets = UIEdgeInsets(top: 8, left: 8, bottom: 8, right: 4)
        button.addAction(UIAction { [weak self] _ in
            guard let id = self?.commandId else {
                return
            }

            self?.resolve?(id, action)
        }, for: .touchUpInside)
        return button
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
        column.addArrangedSubview(footer)
        column.addArrangedSubview(notes)
        column.pin(to: contentView, top: 4, bottom: 4)
        NSLayoutConstraint.activate([
            inner.topAnchor.constraint(equalTo: bubble.topAnchor, constant: 8),
            inner.bottomAnchor.constraint(equalTo: bubble.bottomAnchor, constant: -8),
            inner.leadingAnchor.constraint(equalTo: bubble.leadingAnchor, constant: 12),
            inner.trailingAnchor.constraint(equalTo: bubble.trailingAnchor, constant: -12),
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
        /* the status line says Queued */
        case .sending, .queued: nil
        case .steering: "Steering"
        case .failed: "Run failed."
        case .unconfirmed: "Not confirmed."
        case .rejected: "Not sent."
        case .checking: "Checking…"
        case .dispatchUnknown: "May have run."
        case .interrupted: "Run interrupted."
        case .cancelled: "Cancelled."
        case .sent: nil
        }
    }

    /* failed and unconfirmed act in the composer queue */
    static func actions(_ state: SendState) -> [SendResolution] {
        switch state {
        case .sending: [.stop]
        case .interrupted: [.retry]
        case .dispatchUnknown: [.markDone, .sendAsNew, .cancel]
        default: []
        }
    }
}

extension SendResolution {
    var title: String {
        switch self {
        case .retry: "Retry"
        case .markDone: "Mark done"
        case .sendAsNew: "Send again"
        case .cancel: "Cancel"
        case .stop: "Stop"
        case .discard: "Discard"
        }
    }
}
