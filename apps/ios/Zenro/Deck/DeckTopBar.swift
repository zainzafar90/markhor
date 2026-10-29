import UIKit

final class DeckTopBar: UIView {
    let pill = UsageIslandPill()
    let settings = UIButton(type: .system)
    let newChat = UIButton(type: .system)
    private let title = UILabel()
    private let dot = UIView()
    private let connection = UILabel()

    override init(frame: CGRect) {
        super.init(frame: frame)
        title.text = "Inbox"
        title.font = R4Font.ui(24, .semibold, style: .title2)
        title.textColor = .r4(\.text)
        connection.font = R4Font.ui(12, .regular, style: .caption1)
        connection.textColor = .r4(\.muted)
        dot.layer.cornerRadius = 4
        settings.setImage(LucideIcon.sliders.image, for: .normal)
        settings.tintColor = .r4(\.text)
        settings.accessibilityLabel = "Settings"
        newChat.setImage(LucideIcon.plus.image, for: .normal)
        newChat.tintColor = .r4(\.text)
        newChat.accessibilityLabel = "New chat"
        newChat.accessibilityIdentifier = "new-chat"
        pill.accessibilityIdentifier = "usage-pill"

        let status = UIStackView(arrangedSubviews: [dot, connection])
        status.spacing = 5
        status.alignment = .center

        let stack = UIStackView(arrangedSubviews: [title, status, UIView(), pill, newChat, settings])
        stack.spacing = 10
        stack.alignment = .center
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)

        NSLayoutConstraint.activate([
            dot.widthAnchor.constraint(equalToConstant: 8),
            dot.heightAnchor.constraint(equalToConstant: 8),
            newChat.widthAnchor.constraint(equalToConstant: 40),
            newChat.heightAnchor.constraint(equalToConstant: 44),
            settings.widthAnchor.constraint(equalToConstant: 40),
            settings.heightAnchor.constraint(equalToConstant: 44),
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -8),
            stack.topAnchor.constraint(equalTo: topAnchor, constant: 4),
            stack.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -4),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(connection state: ConnectionState, usage: UsageIsland?) {
        dot.backgroundColor = state.dot
        connection.text = state == .connected ? nil : state.word
        dot.accessibilityLabel = state.word
        pill.configure(usage)
    }
}
