import UIKit

final class DeckTopBar: UIView {
    let pill = UsageIslandPill()
    let settings = HeaderGlyph.button("slider.horizontal.3", label: "Settings")
    let newChat = HeaderGlyph.button("plus", label: "New chat")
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
        newChat.accessibilityIdentifier = "new-chat"
        pill.accessibilityIdentifier = "usage-pill"

        let status = UIStackView(arrangedSubviews: [dot, connection])
        status.spacing = 5
        status.alignment = .center

        let stack = UIStackView(arrangedSubviews: [title, status, UIView(), pill, HeaderActionGroup([newChat, settings])])
        stack.spacing = 8
        stack.alignment = .center
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)

        NSLayoutConstraint.activate([
            stack.heightAnchor.constraint(greaterThanOrEqualToConstant: HeaderGlyph.hit),
            dot.widthAnchor.constraint(equalToConstant: 8),
            dot.heightAnchor.constraint(equalToConstant: 8),
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -16),
            stack.topAnchor.constraint(equalTo: topAnchor, constant: 4),
            stack.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -4),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        TapArea.hit(super.hitTest(point, with: event), at: point, in: self, among: TapArea.controls(in: self))
    }

    func show(connection state: ConnectionState, usage: UsageIsland?) {
        dot.backgroundColor = state.dot
        connection.text = state == .connected ? nil : state.word
        dot.accessibilityLabel = state.word
        pill.configure(usage)
    }
}
