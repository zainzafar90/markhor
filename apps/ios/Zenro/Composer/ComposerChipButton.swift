import UIKit

final class ComposerChipButton: UIButton {
    init(title: String, mono: Bool = false) {
        super.init(frame: .zero)
        titleLabel?.font = mono ? R4Font.mono(13, .regular, style: .footnote) : R4Font.ui(13, .medium, style: .footnote)
        setTitle(title, for: .normal)
        contentEdgeInsets = UIEdgeInsets(top: 7, left: 11, bottom: 7, right: 11)
        layer.borderWidth = 1 / UIScreen.main.scale
        titleLabel?.lineBreakMode = .byTruncatingTail
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chip: ComposerChipButton, _) in
            chip.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { alpha = isHighlighted ? 0.55 : 1 }
    }

    override var isEnabled: Bool {
        didSet { alpha = isEnabled ? 1 : 0.4 }
    }

    private func recolor() {
        setTitleColor(.r4(\.muted), for: .normal)
        layer.cornerRadius = R4Theme.radii.chip
        layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
    }
}

enum ComposerChips {
    static func row(_ chips: [UIView]) -> UIScrollView {
        let stack = UIStackView(arrangedSubviews: chips)
        let scroll = UIScrollView()

        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false
        scroll.showsHorizontalScrollIndicator = false
        scroll.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor),
            stack.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor),
            stack.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor, constant: 12),
            stack.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor, constant: -12),
            scroll.heightAnchor.constraint(equalTo: scroll.contentLayoutGuide.heightAnchor),
        ])
        return scroll
    }
}
