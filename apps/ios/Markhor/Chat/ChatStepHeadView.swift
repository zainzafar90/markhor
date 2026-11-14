import UIKit

/* icon, muted text, then the chevron straight after the text */
final class ChatStepHeadView: UIControl {
    private let iconBox = UIView()
    private let icon = UIImageView()
    private let spinner = UIActivityIndicatorView(style: .medium)
    private let label = UILabel()
    private let mark = UILabel()
    private let chevron = UIImageView()
    private let tail = UIView()
    private var lineHeights: [NSLayoutConstraint] = []
    private var iconCentres: [NSLayoutConstraint] = []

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
            iconCentres.append(child.centerYAnchor.constraint(equalTo: iconBox.topAnchor))
        }
        iconBox.widthAnchor.constraint(equalToConstant: 16).isActive = true
        chevron.widthAnchor.constraint(equalToConstant: 12).isActive = true
        chevron.heightAnchor.constraint(equalToConstant: 12).isActive = true

        let spacer = UIView()
        let marks = UIStackView(arrangedSubviews: [mark, chevron])
        let row = UIStackView(arrangedSubviews: [iconBox, label, tail, spacer])

        marks.spacing = 6
        marks.alignment = .center
        marks.translatesAutoresizingMaskIntoConstraints = false
        tail.addSubview(marks)
        lineHeights = [marks.heightAnchor.constraint(equalToConstant: 17)]
        NSLayoutConstraint.activate(lineHeights + iconCentres + [
            marks.leadingAnchor.constraint(equalTo: tail.leadingAnchor),
            marks.trailingAnchor.constraint(equalTo: tail.trailingAnchor),
            marks.bottomAnchor.constraint(equalTo: tail.bottomAnchor),
        ])
        spacer.setContentHuggingPriority(.defaultLow - 1, for: .horizontal)
        tail.setContentHuggingPriority(.required, for: .horizontal)
        tail.setContentCompressionResistancePriority(.required, for: .horizontal)
        row.spacing = 6
        row.alignment = .fill
        row.isUserInteractionEnabled = false
        row.translatesAutoresizingMaskIntoConstraints = false
        addSubview(row)
        NSLayoutConstraint.activate([
            row.leadingAnchor.constraint(equalTo: leadingAnchor),
            row.trailingAnchor.constraint(equalTo: trailingAnchor),
            row.centerYAnchor.constraint(equalTo: centerYAnchor),
            row.topAnchor.constraint(greaterThanOrEqualTo: topAnchor, constant: 4),
            row.bottomAnchor.constraint(lessThanOrEqualTo: bottomAnchor, constant: -4),
        ])
        heightAnchor.constraint(greaterThanOrEqualToConstant: 36).isActive = true
        isAccessibilityElement = true
        accessibilityTraits = .button
    }

    /* only a group summary may wrap */
    enum Lines {
        case one
        case two
    }

    func show(icon kind: ChatStepIcon, working: Bool, text: String, failed: Bool, open: Bool, lines: Lines = .one) {
        icon.image = UIImage(systemName: kind.symbol)
        icon.isHidden = working
        working ? spinner.startAnimating() : spinner.stopAnimating()
        label.text = text
        if traitCollection.preferredContentSizeCategory.isAccessibilityCategory {
            label.numberOfLines = 0
        } else {
            label.numberOfLines = lines == .two ? 2 : 1
        }

        label.lineBreakMode = .byTruncatingTail
        mark.isHidden = !failed

        let line = label.font.lineHeight

        lineHeights.forEach { $0.constant = line }
        iconCentres.forEach { $0.constant = line / 2 }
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
