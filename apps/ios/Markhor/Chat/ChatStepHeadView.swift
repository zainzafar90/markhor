import UIKit

/* mark and chevron flow after the text */
final class ChatStepHeadView: UIControl {
    private let iconBox = UIView()
    private let icon = UIImageView()
    private let spinner = UIActivityIndicatorView(style: .medium)
    private let label = UILabel()
    private var iconCentres: [NSLayoutConstraint] = []
    private var shown = Shown(text: "", failed: false, open: false, lines: 1)
    private var fittedWidth: CGFloat = 0
    private let thumbs = ChatStepThumbsView()
    private var rowTrailing: NSLayoutConstraint?
    private var rowBeforeThumbs: NSLayoutConstraint?
    private var tallest: NSLayoutConstraint?

    private struct Shown {
        let text: String
        let failed: Bool
        let open: Bool
        let lines: Int
    }

    override init(frame: CGRect) {
        super.init(frame: frame)
        buildLayout()
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatStepHeadView, _) in
            view.applyTheme()
            view.refit(force: true)
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    private func buildLayout() {
        label.font = R4Font.ui(14, .regular, style: .subheadline)
        label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        label.lineBreakMode = .byWordWrapping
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
        NSLayoutConstraint.activate(iconCentres)

        let row = UIStackView(arrangedSubviews: [iconBox, label])

        row.spacing = 6
        row.alignment = .fill
        row.isUserInteractionEnabled = false
        row.translatesAutoresizingMaskIntoConstraints = false
        addSubview(row)
        thumbs.translatesAutoresizingMaskIntoConstraints = false
        thumbs.isHidden = true
        addSubview(thumbs)
        rowTrailing = row.trailingAnchor.constraint(equalTo: trailingAnchor)
        rowBeforeThumbs = row.trailingAnchor.constraint(equalTo: thumbs.leadingAnchor, constant: -8)
        tallest = heightAnchor.constraint(greaterThanOrEqualToConstant: 35)
        NSLayoutConstraint.activate([
            row.leadingAnchor.constraint(equalTo: leadingAnchor),
            thumbs.trailingAnchor.constraint(equalTo: trailingAnchor),
            thumbs.centerYAnchor.constraint(equalTo: centerYAnchor),
            row.topAnchor.constraint(equalTo: topAnchor, constant: 9),
            row.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -9),
        ])
        rowTrailing?.isActive = true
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

        let unlimited = traitCollection.preferredContentSizeCategory.isAccessibilityCategory

        label.numberOfLines = unlimited ? 0 : (lines == .two ? 2 : 1)
        shown = Shown(text: text, failed: failed, open: open, lines: unlimited ? 0 : label.numberOfLines)
        iconCentres.forEach { $0.constant = label.font.lineHeight / 2 }
        label.attributedText = ChatStepTail.attributed(text, font: label.font, failed: failed, open: open)
        fittedWidth = 0
        setNeedsLayout()
    }

    /* fixed 35pt row; loading never moves it */
    func showImages(_ images: StepImages, actions: ChatRowActions) {
        thumbs.show(images, actions: actions)

        let present = !images.shown.isEmpty

        rowTrailing?.isActive = !present
        rowBeforeThumbs?.isActive = present
        tallest?.isActive = present
        fittedWidth = 0
        accessibilityCustomActions = images.shown.map { file in
            UIAccessibilityCustomAction(name: "Open \(file.name)") { _ in
                actions.openImage(file)

                return true
            }
        }
        setNeedsLayout()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        refit(force: false)
    }

    private func refit(force: Bool) {
        let width = label.bounds.width

        guard width > 0, shown.lines > 0, force || width != fittedWidth else {
            return
        }

        fittedWidth = width
        label.attributedText = ChatStepTail.fitted(
            shown.text, font: label.font, failed: shown.failed, open: shown.open, width: width, lines: shown.lines
        )
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.55 : 1 }
    }

    private func applyTheme() {
        icon.tintColor = .r4(\.muted)
        spinner.color = .r4(\.muted)
    }
}
