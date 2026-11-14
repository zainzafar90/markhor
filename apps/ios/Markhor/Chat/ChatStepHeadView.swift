import UIKit

/* icon, muted text, then the chevron straight after the text */
final class ChatStepHeadView: UIControl {
    private let iconBox = UIView()
    private let icon = UIImageView()
    private let spinner = UIActivityIndicatorView(style: .medium)
    private let label = UILabel()
    private let mark = UILabel()
    private let chevron = UIImageView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        buildLayout()
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatStepHeadView, _) in
            view.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    private func buildLayout() {
        label.font = R4Font.ui(14, .regular, style: .subheadline)
        label.setContentHuggingPriority(.required, for: .horizontal)
        label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        mark.font = R4Font.mono(14, .regular, style: .subheadline)
        mark.text = "\u{00D7}"
        [mark, chevron].forEach {
            $0.setContentHuggingPriority(.required, for: .horizontal)
            $0.setContentCompressionResistancePriority(.required, for: .horizontal)
        }
        icon.contentMode = .scaleAspectFit
        icon.preferredSymbolConfiguration = UIImage.SymbolConfiguration(textStyle: .subheadline)
        spinner.transform = CGAffineTransform(scaleX: 0.7, y: 0.7)
        [icon, spinner].forEach { child in
            child.translatesAutoresizingMaskIntoConstraints = false
            iconBox.addSubview(child)
            child.centerXAnchor.constraint(equalTo: iconBox.centerXAnchor).isActive = true
            child.centerYAnchor.constraint(equalTo: iconBox.centerYAnchor).isActive = true
        }
        iconBox.widthAnchor.constraint(equalToConstant: 16).isActive = true
        chevron.widthAnchor.constraint(equalToConstant: 12).isActive = true
        chevron.heightAnchor.constraint(equalToConstant: 12).isActive = true

        let spacer = UIView()
        let row = UIStackView(arrangedSubviews: [iconBox, label, mark, chevron, spacer])

        spacer.setContentHuggingPriority(.defaultLow - 1, for: .horizontal)
        row.spacing = 6
        row.alignment = .center
        row.isUserInteractionEnabled = false
        row.pin(to: self, top: 4, bottom: 4, side: 0)
        heightAnchor.constraint(greaterThanOrEqualToConstant: 36).isActive = true
        isAccessibilityElement = true
        accessibilityTraits = .button
    }

    func show(icon kind: ChatStepIcon, working: Bool, text: String, failed: Bool, open: Bool) {
        icon.image = UIImage(systemName: kind.symbol)
        icon.isHidden = working
        working ? spinner.startAnimating() : spinner.stopAnimating()
        label.text = text
        label.numberOfLines = traitCollection.preferredContentSizeCategory.isAccessibilityCategory ? 0 : 2
        label.lineBreakMode = .byTruncatingTail
        mark.isHidden = !failed
        chevron.image = (open ? LucideIcon.chevronDown : LucideIcon.chevronRight).image
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.55 : 1 }
    }

    private func applyTheme() {
        label.textColor = .r4(\.muted)
        icon.tintColor = .r4(\.muted)
        spinner.color = .r4(\.muted)
        mark.textColor = .r4(\.failed)
        chevron.tintColor = .r4(\.faint)
    }
}
