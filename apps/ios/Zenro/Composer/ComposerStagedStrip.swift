import UIKit

/* uploaded files waiting for the next send */
final class ComposerStagedStrip: UIView {
    var remove: (String) -> Void = { _ in }
    private let stack = UIStackView()
    private let scroll = UIScrollView()

    init() {
        super.init(frame: .zero)
        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false
        scroll.showsHorizontalScrollIndicator = false
        scroll.addSubview(stack)
        scroll.pin(to: self, top: 0, bottom: 0, side: 0)
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor),
            stack.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor),
            stack.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor, constant: 12),
            stack.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor, constant: -12),
            scroll.heightAnchor.constraint(equalTo: scroll.contentLayoutGuide.heightAnchor),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ staged: [StagedAttachment]) {
        stack.arrangedSubviews.forEach { $0.removeFromSuperview() }
        isHidden = staged.isEmpty
        staged.forEach { stack.addArrangedSubview(chip($0)) }
    }

    private func chip(_ item: StagedAttachment) -> UIView {
        let thumb = UIImageView(image: item.thumbnail ?? (item.isImage ? LucideIcon.image : LucideIcon.file).image)
        let name = UILabel()
        let close = UIButton(type: .system)

        thumb.contentMode = item.thumbnail == nil ? .scaleAspectFit : .scaleAspectFill
        thumb.clipsToBounds = true
        thumb.tintColor = .r4(\.muted)
        thumb.layer.cornerRadius = 4
        name.text = item.name
        name.font = R4Font.mono(12, .regular, style: .footnote)
        name.textColor = .r4(\.muted)
        name.lineBreakMode = .byTruncatingMiddle
        name.widthAnchor.constraint(lessThanOrEqualToConstant: 140).isActive = true
        close.setImage(LucideIcon.close.image, for: .normal)
        close.tintColor = .r4(\.muted)
        close.accessibilityLabel = "Remove \(item.name)"
        close.addAction(UIAction { [weak self] _ in self?.remove(item.id) }, for: .touchUpInside)
        close.widthAnchor.constraint(equalToConstant: 32).isActive = true
        thumb.widthAnchor.constraint(equalToConstant: 28).isActive = true
        thumb.heightAnchor.constraint(equalToConstant: 28).isActive = true

        let row = UIStackView(arrangedSubviews: [thumb, name, close])
        let box = UIView()

        row.spacing = 6
        row.alignment = .center
        row.pin(to: box, top: 4, bottom: 4, side: 6)
        box.layer.borderWidth = 1 / UIScreen.main.scale
        box.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        box.layer.cornerRadius = R4Theme.radii.chip
        return box
    }
}
