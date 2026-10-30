import UIKit

/* the empty second column */
final class ChatPlaceholderViewController: UIViewController {
    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)

        let label = UILabel()

        label.text = "Pick a chat"
        label.font = R4Font.ui(15, .regular)
        label.textColor = .r4(\.faint)
        label.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(label)
        NSLayoutConstraint.activate([
            label.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            label.centerYAnchor.constraint(equalTo: view.centerYAnchor),
        ])
        label.accessibilityIdentifier = "pick-a-chat"
        addColumnRule()
    }

    private func addColumnRule() {
        let rule = UIView()

        rule.backgroundColor = .r4(\.line)
        rule.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(rule)
        NSLayoutConstraint.activate([
            rule.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            rule.topAnchor.constraint(equalTo: view.topAnchor),
            rule.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            rule.widthAnchor.constraint(equalToConstant: 1 / UIScreen.main.scale),
        ])
    }
}
