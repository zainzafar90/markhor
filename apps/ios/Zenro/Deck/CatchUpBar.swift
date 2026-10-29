import UIKit

/* sits above the open chat while Catch up walks the changed chats */
final class CatchUpBar: UIView {
    static let height: CGFloat = 44

    private let position = UILabel()
    private let reason = UILabel()
    let forward = UIButton(type: .system)
    let finish = UIButton(type: .system)

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = .r4(\.raised)
        position.font = R4Font.mono(13, .medium, style: .footnote)
        position.textColor = .r4(\.text)
        reason.font = R4Font.ui(13, .regular, style: .footnote)
        reason.textColor = .r4(\.muted)
        style(forward, "Next", id: "catch-up-forward", weight: .semibold)
        style(finish, "Done", id: "catch-up-finish", weight: .regular)

        let line = UIView()
        line.backgroundColor = .r4(\.line)
        line.translatesAutoresizingMaskIntoConstraints = false

        let stack = UIStackView(arrangedSubviews: [position, reason, UIView(), finish, forward])
        stack.spacing = 10
        stack.alignment = .center
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        addSubview(line)

        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 16),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -8),
            stack.topAnchor.constraint(equalTo: topAnchor),
            stack.bottomAnchor.constraint(equalTo: bottomAnchor),
            line.leadingAnchor.constraint(equalTo: leadingAnchor),
            line.trailingAnchor.constraint(equalTo: trailingAnchor),
            line.bottomAnchor.constraint(equalTo: bottomAnchor),
            line.heightAnchor.constraint(equalToConstant: 1),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    private func style(_ button: UIButton, _ title: String, id: String, weight: UIFont.Weight) {
        button.setTitle(title, for: .normal)
        button.titleLabel?.font = R4Font.ui(15, weight, style: .subheadline)
        button.tintColor = .r4(\.text)
        button.accessibilityIdentifier = id
        button.contentEdgeInsets = UIEdgeInsets(top: 10, left: 10, bottom: 10, right: 10)
    }

    func show(_ walk: CatchUpWalk) {
        position.text = walk.position
        reason.text = walk.current.map { AwayText.tag($0.reason) }
        forward.setTitle(walk.isLast ? "Finish" : "Next", for: .normal)
    }
}
