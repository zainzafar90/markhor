import UIKit

/* one flat style for floating controls */
@MainActor
enum ChatGalleryChrome {
    static let height = HeaderMetrics.pillHeight
    static let gap: CGFloat = 8
    static let bottomGap: CGFloat = 12
    static let top = gap + height + gap
    static let bottom = bottomGap + height + gap

    static func style(_ chip: UIView) {
        chip.layer.borderWidth = 1 / UIScreen.main.scale
        chip.layer.cornerRadius = height / 2
        recolor(chip)
        chip.registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chip: UIView, _) in
            recolor(chip)
        }
    }

    /* fit-scale picture stays clear of these */
    static func fitInsets(safe: UIEdgeInsets) -> UIEdgeInsets {
        UIEdgeInsets(top: safe.top + top, left: safe.left, bottom: safe.bottom + bottom, right: safe.right)
    }

    private static func recolor(_ chip: UIView) {
        chip.backgroundColor = .r4(\.raised)
        chip.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: chip.traitCollection).cgColor
    }
}

final class ChatGalleryCaption: UIView {
    private let label = UILabel()

    var text: String? {
        didSet {
            label.text = text
            isHidden = text == nil
        }
    }

    override init(frame: CGRect) {
        super.init(frame: frame)
        isAccessibilityElement = false
        label.font = R4Font.ui(13, .regular, style: .footnote)
        label.textColor = .r4(\.text)
        label.lineBreakMode = .byTruncatingMiddle
        label.translatesAutoresizingMaskIntoConstraints = false
        addSubview(label)
        NSLayoutConstraint.activate([
            heightAnchor.constraint(equalToConstant: ChatGalleryChrome.height),
            label.centerYAnchor.constraint(equalTo: centerYAnchor),
            label.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 14),
            label.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -14),
        ])
        ChatGalleryChrome.style(self)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }
}

final class ChatGalleryCloseButton: UIButton {
    override init(frame: CGRect) {
        super.init(frame: frame)
        setImage(LucideIcon.close.image, for: .normal)
        tintColor = .r4(\.text)
        accessibilityLabel = "Close"
        ChatGalleryChrome.style(self)
        NSLayoutConstraint.activate([
            widthAnchor.constraint(equalToConstant: ChatGalleryChrome.height),
            heightAnchor.constraint(equalToConstant: ChatGalleryChrome.height),
        ])
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /* drawn 32, tappable 44 */
    override func point(inside point: CGPoint, with event: UIEvent?) -> Bool {
        bounds.insetBy(dx: -6, dy: -6).contains(point)
    }
}
