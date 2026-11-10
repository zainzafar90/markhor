import UIKit

/* queued messages wait above the field */
final class ComposerQueueView: UIStackView {
    var resolve: (String, SendResolution) -> Void = { _, _ in }
    var sendNow: (String) -> Void = { _ in }
    var edit: (QueuedMessage) -> Void = { _ in }
    var editQueued: (QueuedMessage) -> Void = { _ in }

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
        let now = button("Send now") { [weak self] in self?.sendNow(message.commandId) }

        text.text = Self.line(message)
        text.font = R4Font.ui(14, .regular, style: .subheadline)
        text.textColor = message.state == .failed ? .r4(\.failed) : .r4(\.muted)
        text.lineBreakMode = .byTruncatingTail
        text.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        now.isHidden = !message.canSendNow

        let stack = UIStackView(arrangedSubviews: [text, now])

        if message.state == .rejected {
            stack.addArrangedSubview(button("Edit") { [weak self] in self?.edit(message) })
        }

        if message.state == .queued {
            stack.addArrangedSubview(button("Edit") { [weak self] in self?.editQueued(message) })
        }

        for action in message.resolutions {
            stack.addArrangedSubview(button(Self.title(action, message.state)) { [weak self] in
                self?.resolve(message.commandId, action)
            })
        }

        stack.spacing = 2
        stack.alignment = .center
        return stack
    }

    private static func line(_ message: QueuedMessage) -> String {
        let body = message.attachments > 0 ? "\(message.text) +\(message.attachments)" : message.text

        switch message.state {
        case .failed: return "Run failed: \(body)"
        case .dispatchUnknown: return "May have run: \(body)"
        case .unconfirmed: return "Not confirmed: \(body)"
        case .rejected: return "\(message.problem ?? "Not sent"): \(body)"
        case .checking: return "Checking: \(body)"
        default: return body
        }
    }

    /* "Remove" while waiting; "Cancel" once tried */
    private static func title(_ action: SendResolution, _ state: SendState) -> String {
        if action == .cancel, state == .queued {
            return "Remove"
        }

        return action.title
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
