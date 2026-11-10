import UIKit

/* fixed-width code: scrolls sideways, never wraps */
final class ChatCodeBlockView: UIView {
    private let scroll = UIScrollView()
    private let label = UILabel()
    private var shown: String?
    private var spans: [CodeSpan] = []
    private var shownFont: UIFont?

    init() {
        super.init(frame: .zero)
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.masksToBounds = true
        label.numberOfLines = 0
        label.translatesAutoresizingMaskIntoConstraints = false
        scroll.showsHorizontalScrollIndicator = false
        scroll.alwaysBounceHorizontal = false
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.addSubview(label)
        addSubview(scroll)

        let height = scroll.heightAnchor.constraint(equalTo: scroll.contentLayoutGuide.heightAnchor)

        height.priority = .required
        NSLayoutConstraint.activate([
            scroll.topAnchor.constraint(equalTo: topAnchor),
            scroll.bottomAnchor.constraint(equalTo: bottomAnchor),
            scroll.leadingAnchor.constraint(equalTo: leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: trailingAnchor),
            height,
            label.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor, constant: 10),
            label.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor, constant: -10),
            label.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor, constant: 12),
            label.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor, constant: -12),
        ])
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatCodeBlockView, _) in
            view.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ code: String, language: String?) {
        let font = ChatCodeFont.current.font(13 * ChatTextSize.current.factor, style: .footnote)
        let text = code.hasSuffix("\n") ? String(code.dropLast()) : code

        if shown != text {
            shown = text
            spans = ChatCodeColour.spans(text, language: language)
        } else if shownFont == font {
            return
        }

        shownFont = font
        render()
    }

    private func render() {
        guard let shown, let font = shownFont else {
            return
        }

        label.attributedText = ChatCodeColour.attributed(shown, spans: spans, font: font)
    }

    private func applyTheme() {
        layer.cornerRadius = R4Theme.radii.card
        layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        backgroundColor = .r4(\.panel)
        label.textColor = .r4(\.text)
        render()
    }
}
