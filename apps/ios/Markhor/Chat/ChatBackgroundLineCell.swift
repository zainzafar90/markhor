import UIKit

/* "2 running tasks": muted like a step row, opens the list */
final class ChatBackgroundLineCell: UICollectionViewCell {
    private let label = UILabel()
    private let chevron = UIImageView()
    private let button = UIControl()
    private var open: (() -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        label.font = R4Font.ui(14, .regular, style: .subheadline)
        label.numberOfLines = 0
        label.setContentHuggingPriority(.required, for: .horizontal)
        chevron.image = LucideIcon.chevronRight.image
        chevron.setContentHuggingPriority(.required, for: .horizontal)
        chevron.widthAnchor.constraint(equalToConstant: 12).isActive = true
        chevron.heightAnchor.constraint(equalToConstant: 12).isActive = true

        let row = UIStackView(arrangedSubviews: [label, chevron, UIView()])

        row.spacing = 6
        row.alignment = .center
        row.isUserInteractionEnabled = false
        row.pin(to: button, top: 4, bottom: 4, side: 0)
        button.heightAnchor.constraint(greaterThanOrEqualToConstant: 36).isActive = true
        button.accessibilityTraits = .button
        button.isAccessibilityElement = true
        button.addTarget(self, action: #selector(tapped), for: .touchUpInside)
        button.pin(to: contentView, top: 2, bottom: 2)
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (cell: ChatBackgroundLineCell, _) in
            cell.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(count: Int, open: @escaping () -> Void) {
        self.open = open
        label.text = ChatBackgroundRules.lineText(count: count)
        button.accessibilityLabel = "\(ChatBackgroundRules.lineText(count: count)), opens the list"
    }

    @objc private func tapped() {
        open?()
    }

    private func applyTheme() {
        label.textColor = .r4(\.muted)
        chevron.tintColor = .r4(\.faint)
    }
}
