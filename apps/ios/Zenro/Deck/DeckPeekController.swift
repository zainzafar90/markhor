import UIKit

/* long-press preview: facts only, nothing to decide on */
final class DeckPeekController: UIViewController {
    private let card: InboxCard

    init(card: InboxCard) {
        self.card = card
        super.init(nibName: nil, bundle: nil)
        preferredContentSize = CGSize(width: 0, height: 150)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.card)

        let title = label(card.title, R4Font.ui(17, .semibold), .r4(\.text), lines: 2)
        let meta = label(
            [card.projectName, card.status.word].compactMap { $0 }.joined(separator: "  \u{00B7}  "),
            R4Font.ui(13), .r4(\.muted), lines: 1
        )
        let ask = label(card.ask?.label ?? card.failReason ?? "", R4Font.ui(14), .r4(\.muted), lines: 3)
        let stack = UIStackView(arrangedSubviews: [title, meta, ask])
        stack.axis = .vertical
        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stack)

        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: view.topAnchor, constant: 16),
            stack.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 16),
            stack.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -16),
        ])
    }

    private func label(_ text: String, _ font: UIFont, _ color: UIColor, lines: Int) -> UILabel {
        let label = UILabel()
        label.text = text
        label.font = font
        label.textColor = color
        label.numberOfLines = lines
        return label
    }
}
