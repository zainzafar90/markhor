import UIKit

/* one quiet line above the card, under the closing box */
final class ComposerCacheNotice: UIView {
    var compact: () -> Void = {}
    var sendAsIs: () -> Void = {}
    var dismiss: () -> Void = {}
    private let label = UILabel()
    private let compactButton = UIButton(type: .system)
    private let dismissButton = UIButton(type: .system)
    private var compactsFirst = false

    init() {
        super.init(frame: .zero)
        label.font = R4Font.ui(13, .regular, style: .footnote)
        label.numberOfLines = 2
        label.adjustsFontForContentSizeCategory = true
        compactButton.setTitle("Compact first", for: .normal)
        compactButton.titleLabel?.font = R4Font.ui(13, .medium, style: .footnote)
        dismissButton.setTitle("Dismiss", for: .normal)
        dismissButton.titleLabel?.font = R4Font.ui(13, .regular, style: .footnote)
        dismissButton.accessibilityLabel = "Dismiss cache notice"
        compactButton.addAction(UIAction { [weak self] _ in
            guard let self else { return }

            compactsFirst ? sendAsIs() : compact()
        }, for: .touchUpInside)
        dismissButton.addAction(UIAction { [weak self] _ in self?.dismiss() }, for: .touchUpInside)

        let actions = UIStackView(arrangedSubviews: [compactButton, dismissButton, UIView()])

        actions.spacing = 16

        let column = UIStackView(arrangedSubviews: [label, actions])

        column.axis = .vertical
        column.pin(to: self, top: 2, bottom: 2, side: 8)
        isHidden = true
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ComposerCacheNotice, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /* will-compact: one choice, send as is; else compact or dismiss */
    func show(_ view: CacheNoticeView?) {
        compactsFirst = view?.compactsFirst ?? false
        label.text = view?.text
        compactButton.setTitle(compactsFirst ? "Send without compacting" : "Compact first", for: .normal)
        dismissButton.isHidden = compactsFirst
        isHidden = view == nil
    }

    private func recolor() {
        label.textColor = .r4(\.muted)
        compactButton.tintColor = .r4(\.accent)
        dismissButton.tintColor = .r4(\.muted)
    }
}
