import UIKit

/* floats above the bar: opening it moves nothing */
final class ComposerSuggestView: UIView {
    static let rowHeight: CGFloat = 48
    static let maxRows = 4

    var pick: (Suggestion) -> Void = { _ in }
    private let scroll = UIScrollView()
    private let stack = UIStackView()
    private let note = UILabel()
    private var height: NSLayoutConstraint!

    init() {
        super.init(frame: .zero)
        isHidden = true
        layer.cornerRadius = R4Theme.radii.composer
        layer.borderWidth = 1 / UIScreen.main.scale
        clipsToBounds = true
        stack.axis = .vertical
        note.font = R4Font.ui(12, .regular, style: .caption1)
        note.numberOfLines = 2
        scroll.addSubview(stack)
        addSubview(scroll)
        [scroll, stack].forEach { $0.translatesAutoresizingMaskIntoConstraints = false }
        height = heightAnchor.constraint(equalToConstant: 0)
        NSLayoutConstraint.activate([
            height,
            scroll.topAnchor.constraint(equalTo: topAnchor),
            scroll.bottomAnchor.constraint(equalTo: bottomAnchor),
            scroll.leadingAnchor.constraint(equalTo: leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: trailingAnchor),
            stack.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor),
            stack.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor),
            stack.leadingAnchor.constraint(equalTo: scroll.frameLayoutGuide.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: scroll.frameLayoutGuide.trailingAnchor),
        ])
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ComposerSuggestView, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ found: Suggestions) {
        stack.arrangedSubviews.forEach { $0.removeFromSuperview() }
        found.items.forEach { stack.addArrangedSubview(row($0)) }

        if let text = found.note {
            note.text = text
            stack.addArrangedSubview(note)
        }

        let rows = CGFloat(min(found.items.count, Self.maxRows))
        let noteHeight: CGFloat = found.note == nil ? 0 : 36

        height.constant = rows * Self.rowHeight + noteHeight
        isHidden = found.items.isEmpty && found.note == nil
        scroll.contentOffset = .zero
    }

    func hide() {
        isHidden = true
    }

    private func row(_ item: Suggestion) -> UIButton {
        var config = UIButton.Configuration.plain()

        config.title = item.label
        config.subtitle = item.detail
        config.titleAlignment = .leading
        config.titleLineBreakMode = .byTruncatingMiddle
        config.baseForegroundColor = .r4(\.text)
        config.contentInsets = NSDirectionalEdgeInsets(top: 6, leading: 14, bottom: 6, trailing: 14)
        config.titleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { attributes in
            var next = attributes
            next.font = R4Font.mono(14, .regular, style: .subheadline)
            return next
        }
        config.subtitleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { attributes in
            var next = attributes
            next.font = R4Font.ui(12, .regular, style: .caption1)
            next.foregroundColor = UIColor.r4(\.muted)
            return next
        }

        let button = UIButton(configuration: config)

        button.contentHorizontalAlignment = .leading
        button.accessibilityLabel = [item.label, item.detail].compactMap { $0 }.joined(separator: ", ")
        button.heightAnchor.constraint(greaterThanOrEqualToConstant: Self.rowHeight).isActive = true
        button.addAction(UIAction { [weak self] _ in self?.pick(item) }, for: .touchUpInside)
        return button
    }

    private func recolor() {
        backgroundColor = .r4(\.panel)
        layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        note.textColor = .r4(\.muted)
    }
}
