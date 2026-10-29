import UIKit

/* group title with a mono count; the shelf toggle reuses it */
final class DeckSectionHeaderCell: UICollectionViewCell {
    private let title = UILabel()
    private let count = UILabel()
    private let chevron = UIImageView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        title.font = R4Font.ui(13, .semibold, style: .footnote)
        title.textColor = .r4(\.muted)
        count.font = R4Font.mono(12, .regular, style: .footnote)
        count.textColor = .r4(\.faint)
        chevron.tintColor = .r4(\.faint)
        chevron.contentMode = .scaleAspectFit

        let stack = UIStackView(arrangedSubviews: [title, count, chevron, UIView()])
        stack.spacing = 6
        stack.alignment = .center
        stack.translatesAutoresizingMaskIntoConstraints = false
        contentView.addSubview(stack)

        NSLayoutConstraint.activate([
            chevron.widthAnchor.constraint(equalToConstant: 12),
            chevron.heightAnchor.constraint(equalToConstant: 12),
            stack.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 20),
            stack.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -20),
            stack.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 14),
            stack.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -6),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(title text: String, count number: Int, chevron icon: LucideIcon?) {
        title.text = text
        count.text = "\(number)"
        chevron.image = icon?.image
        chevron.isHidden = icon == nil
        accessibilityLabel = "\(text), \(number)"
        accessibilityTraits = icon == nil ? .header : .button
    }
}
