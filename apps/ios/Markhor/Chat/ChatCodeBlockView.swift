import UIKit

/* fixed-width code: scrolls sideways, never wraps */
final class ChatCodeBlockView: UIView {
    private let scroll = UIScrollView()
    private let label = UILabel()
    private let header = ChatCodeHeaderView()
    private var fenceLabel: String?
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
        header.translatesAutoresizingMaskIntoConstraints = false
        header.onCopy = { [weak self] in self?.copyCode() }
        header.onExpand = { [weak self] in self?.expandCode() }
        addSubview(header)
        addSubview(scroll)

        let height = scroll.heightAnchor.constraint(equalTo: scroll.contentLayoutGuide.heightAnchor)

        height.priority = .required
        NSLayoutConstraint.activate([
            header.topAnchor.constraint(equalTo: topAnchor),
            header.leadingAnchor.constraint(equalTo: leadingAnchor),
            header.trailingAnchor.constraint(equalTo: trailingAnchor),
            scroll.topAnchor.constraint(equalTo: header.bottomAnchor),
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
        let text = ChatCodeRules.trimmed(code)

        fenceLabel = ChatCodeRules.languageLabel(language)
        header.show(language: fenceLabel)

        if shown != text {
            shown = text
            spans = ChatCodeColour.spans(text, language: language)
        } else if shownFont == font {
            return
        }

        shownFont = font
        render()
    }

    private func copyCode() {
        guard let shown else {
            return
        }

        UIPasteboard.general.string = shown
        Haptics.tick()
        header.confirmCopy()
    }

    private func expandCode() {
        guard let shown, let host = hostController else {
            return
        }

        let sheet = ChatCodeExpandedSheet(code: shown, language: fenceLabel, spans: spans) { [weak host] in
            host.map { SheetPresenter.top(of: $0).dismiss(animated: true) }
        }

        SheetPresenter.present(sheet, from: host, detents: [.large()])
    }

    private var hostController: UIViewController? {
        var responder: UIResponder? = self

        while let next = responder?.next {
            if let controller = next as? UIViewController {
                return controller
            }

            responder = next
        }

        return nil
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
