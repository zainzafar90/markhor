import UIKit

/* queued messages wait above the field */
final class ComposerQueueView: UIStackView {
    var remove: (String) -> Void = { _ in }
    var sendNow: (String) -> Void = { _ in }

    init() {
        super.init(frame: .zero)
        axis = .vertical
        spacing = 6
    }

    required init(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ queued: [QueuedMessage]) {
        arrangedSubviews.forEach { $0.removeFromSuperview() }
        isHidden = queued.isEmpty
        queued.forEach { addArrangedSubview(row($0)) }
    }

    private func row(_ message: QueuedMessage) -> UIView {
        let text = UILabel()
        let removeButton = button("Remove") { [weak self] in self?.remove(message.commandId) }
        let now = button("Send now") { [weak self] in self?.sendNow(message.commandId) }

        text.text = message.attachments > 0 ? "\(message.text) +\(message.attachments)" : message.text
        text.font = R4Font.ui(14, .regular, style: .subheadline)
        text.textColor = .r4(\.muted)
        text.lineBreakMode = .byTruncatingTail
        text.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        now.isHidden = !message.canSendNow

        let stack = UIStackView(arrangedSubviews: [text, now, removeButton])

        stack.spacing = 6
        stack.alignment = .center
        return stack
    }

    private func button(_ title: String, _ work: @escaping () -> Void) -> UIButton {
        let button = UIButton(type: .system)

        button.setTitle(title, for: .normal)
        button.titleLabel?.font = R4Font.ui(13, .medium, style: .footnote)
        button.setTitleColor(.r4(\.text), for: .normal)
        button.contentEdgeInsets = UIEdgeInsets(top: 8, left: 8, bottom: 8, right: 8)
        button.setContentCompressionResistancePriority(.required, for: .horizontal)
        button.addAction(UIAction { _ in work() }, for: .touchUpInside)
        return button
    }
}
