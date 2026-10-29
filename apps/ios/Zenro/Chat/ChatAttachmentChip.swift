import UIKit

final class ChatAttachmentChip: UIView {
    init(name: String, isImage: Bool) {
        super.init(frame: .zero)
        let icon = UIImageView(image: (isImage ? LucideIcon.image : LucideIcon.file).image)
        let label = UILabel()

        icon.tintColor = .r4(\.muted)
        label.text = name
        label.font = R4Font.mono(12, .regular, style: .footnote)
        label.textColor = .r4(\.muted)
        label.lineBreakMode = .byTruncatingMiddle

        let row = UIStackView(arrangedSubviews: [icon, label])

        row.spacing = 6
        row.alignment = .center
        row.pin(to: self, top: 4, bottom: 4, side: 8)
        icon.widthAnchor.constraint(equalToConstant: 14).isActive = true
        icon.heightAnchor.constraint(equalToConstant: 14).isActive = true
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        layer.cornerRadius = R4Theme.radii.chip
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }
}
