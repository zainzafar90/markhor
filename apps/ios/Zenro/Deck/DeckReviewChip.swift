import UIKit

/* looks like a button; the card tap opens the sheet */
final class DeckReviewChip: UILabel {
    override init(frame: CGRect) {
        super.init(frame: frame)
        text = "Review"
        font = R4Font.ui(13, .semibold, style: .footnote)
        textColor = .r4(\.text)
        textAlignment = .center
        layer.borderWidth = 1
        layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        layer.cornerRadius = R4Theme.radii.button
        setContentHuggingPriority(.required, for: .horizontal)
        setContentCompressionResistancePriority(.required, for: .horizontal)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chip: DeckReviewChip, _) in
            chip.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: chip.traitCollection).cgColor
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func drawText(in rect: CGRect) {
        super.drawText(in: rect.inset(by: UIEdgeInsets(top: 0, left: 12, bottom: 0, right: 12)))
    }

    override var intrinsicContentSize: CGSize {
        let size = super.intrinsicContentSize
        return CGSize(width: size.width + 24, height: 28)
    }
}
