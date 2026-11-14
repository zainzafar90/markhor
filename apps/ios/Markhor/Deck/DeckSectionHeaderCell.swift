import UIKit

final class DeckSectionHeaderCell: UICollectionViewCell {
    private let title = UILabel()
    private let count = UILabel()
    private let chevron = UIImageView()
    private let add = UIButton(type: .system)
    private var onAdd: (() -> Void)?

    override init(frame: CGRect) {
        super.init(frame: frame)
        title.font = R4Font.ui(15, .regular, style: .subheadline)
        title.textColor = .r4(\.muted)
        count.font = R4Font.mono(12, .regular, style: .footnote)
        count.textColor = .r4(\.faint)
        chevron.tintColor = .r4(\.faint)
        chevron.contentMode = .scaleAspectFit
        add.setImage(LucideIcon.plus.image(size: 22), for: .normal)
        add.tintColor = .r4(\.text)
        add.accessibilityLabel = "Add a machine"
        add.addAction(UIAction { [weak self] _ in self?.onAdd?() }, for: .touchUpInside)

        let stack = UIStackView(arrangedSubviews: [title, count, chevron, UIView(), add])
        stack.spacing = 6
        stack.alignment = .center
        stack.translatesAutoresizingMaskIntoConstraints = false
        contentView.addSubview(stack)

        NSLayoutConstraint.activate([
            chevron.widthAnchor.constraint(equalToConstant: 12),
            chevron.heightAnchor.constraint(equalToConstant: 12),
            add.widthAnchor.constraint(equalToConstant: TapArea.minimum),
            add.heightAnchor.constraint(equalToConstant: TapArea.minimum),
            stack.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -8),
            stack.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 8),
            stack.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -2),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(title text: String, count number: Int?, chevron icon: LucideIcon?, onAdd: (() -> Void)? = nil) {
        title.text = text
        count.text = number.map(String.init)
        count.isHidden = number == nil
        chevron.image = icon?.image
        chevron.isHidden = icon == nil
        self.onAdd = onAdd
        add.isHidden = onAdd == nil
        accessibilityLabel = number.map { "\(text), \($0)" } ?? text
        accessibilityTraits = icon == nil ? .header : .button
    }
}
