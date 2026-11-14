import UIKit

final class ChatUserCell: UICollectionViewCell {
    private static let bubbleShare: CGFloat = 0.8
    private static let gridShare: CGFloat = 0.86

    private let bubble = UIView()
    private let text = UILabel()
    private let grid = ChatImageGridView()
    private let chips = UIStackView()
    private let footer = UIStackView()
    private let notes = UIStackView()
    private let column = UIStackView()
    private var commandId: String?
    private var resolve: ((String, SendResolution) -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        bubble.layer.cornerCurve = .continuous
        bubble.layer.borderWidth = 1 / UIScreen.main.scale
        text.numberOfLines = 0
        text.font = R4Font.ui(ChatRichStyle.body.size, .regular)
        chips.axis = .vertical
        chips.alignment = .trailing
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
        configureAttachments(attachments, actions: actions)
        bubble.isHidden = body.isEmpty
        text.accessibilityLabel = body.isEmpty ? nil : [ChatUserMeta.parts(agent: agent, sentAt: sentAt).speech, body].joined(separator: ". ")
        configureState(sendState)
        configureHeld(attachments, actions: actions)
        configureNotes(recovery)
    }

    private func configureAttachments(_ files: [AttachmentView], actions: ChatRowActions) {
        let images = files.filter(\.isImage)
        let others = files.filter { !$0.isImage }

        grid.show(images, actions: actions, available: gridWidth)
        chips.isHidden = others.isEmpty
        others.forEach { chips.addArrangedSubview(ChatAttachmentChip(name: $0.name, isImage: false)) }
    }

    private var gridWidth: CGFloat {
        let width = contentView.bounds.width > 0 ? contentView.bounds.width : UIScreen.main.bounds.width

        return width * Self.gridShare
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        grid.resize(available: gridWidth)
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
        text.translatesAutoresizingMaskIntoConstraints = false
        bubble.addSubview(text)
        column.axis = .vertical
        column.alignment = .trailing
        column.spacing = 2
        column.addArrangedSubview(grid)
        column.addArrangedSubview(chips)
        column.addArrangedSubview(bubble)
        column.setCustomSpacing(8, after: grid)
        column.setCustomSpacing(8, after: chips)
        column.addArrangedSubview(footer)
        column.addArrangedSubview(notes)
        column.pin(to: contentView, top: 4, bottom: 4)
        NSLayoutConstraint.activate([
            text.topAnchor.constraint(equalTo: bubble.topAnchor, constant: 10),
            text.bottomAnchor.constraint(equalTo: bubble.bottomAnchor, constant: -10),
            text.leadingAnchor.constraint(equalTo: bubble.leadingAnchor, constant: 14),
            text.trailingAnchor.constraint(equalTo: bubble.trailingAnchor, constant: -14),
            bubble.widthAnchor.constraint(lessThanOrEqualTo: contentView.widthAnchor, multiplier: Self.bubbleShare),
        ])
    }

    private func applyTheme() {
        bubble.layer.cornerRadius = 21
        bubble.backgroundColor = .r4(\.raised)
        bubble.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        text.textColor = .r4(\.text)
    }
}
