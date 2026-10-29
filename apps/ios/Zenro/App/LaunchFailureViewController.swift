import UIKit

/* the client could not start; say why instead of a blank screen */
final class LaunchFailureViewController: UIViewController {
    private let message: String

    init(message: String) {
        self.message = message
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)

        let label = UILabel()
        label.text = "Zenro could not start.\n\(message)"
        label.numberOfLines = 0
        label.textAlignment = .center
        label.font = R4Font.ui(15)
        label.textColor = .r4(\.muted)
        label.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(label)

        NSLayoutConstraint.activate([
            label.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            label.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 32),
            label.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -32),
        ])
    }
}
