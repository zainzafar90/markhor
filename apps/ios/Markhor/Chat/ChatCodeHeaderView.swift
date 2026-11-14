import UIKit

/* language on the left, copy and expand on the right */
final class ChatCodeHeaderView: UIView {
    var onCopy: (() -> Void)?
    var onExpand: (() -> Void)?
    private let language = UILabel()
    private let copy = UIButton(type: .system)
    private let expand = UIButton(type: .system)
    private let rule = UIView()

    init() {
        super.init(frame: .zero)
        language.font = R4Font.mono(13, .regular, style: .footnote)
        language.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        configure(copy, symbol: "doc.on.doc", label: "Copy code")
        configure(expand, symbol: "arrow.up.left.and.arrow.down.right", label: "Expand code")
        copy.addAction(UIAction { [weak self] _ in self?.onCopy?() }, for: .touchUpInside)
        expand.addAction(UIAction { [weak self] _ in self?.onExpand?() }, for: .touchUpInside)

        let row = UIStackView(arrangedSubviews: [language, UIView(), copy, expand])

        row.alignment = .center
        row.pin(to: self, top: 0, bottom: 0, side: 0)
        row.isLayoutMarginsRelativeArrangement = true
        row.directionalLayoutMargins = NSDirectionalEdgeInsets(top: 0, leading: 12, bottom: 0, trailing: 2)
        rule.translatesAutoresizingMaskIntoConstraints = false
        addSubview(rule)
        NSLayoutConstraint.activate([
            rule.leadingAnchor.constraint(equalTo: leadingAnchor),
            rule.trailingAnchor.constraint(equalTo: trailingAnchor),
            rule.bottomAnchor.constraint(equalTo: bottomAnchor),
            rule.heightAnchor.constraint(equalToConstant: 1 / UIScreen.main.scale),
        ])
        heightAnchor.constraint(equalToConstant: TapArea.minimum).isActive = true
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatCodeHeaderView, _) in
            view.applyTheme()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(language text: String?) {
        language.text = text
    }

    /* the copy glyph turns to a check for a moment */
    func confirmCopy() {
        copy.setImage(UIImage(systemName: "checkmark"), for: .normal)
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.4) { [weak self] in
            self?.copy.setImage(UIImage(systemName: "doc.on.doc"), for: .normal)
        }
    }

    private func configure(_ button: UIButton, symbol: String, label: String) {
        button.setImage(UIImage(systemName: symbol), for: .normal)
        button.setPreferredSymbolConfiguration(UIImage.SymbolConfiguration(pointSize: 15, weight: .regular), forImageIn: .normal)
        button.accessibilityLabel = label
        button.widthAnchor.constraint(equalToConstant: TapArea.minimum).isActive = true
        button.heightAnchor.constraint(equalToConstant: TapArea.minimum).isActive = true
    }

    private func applyTheme() {
        language.textColor = .r4(\.muted)
        copy.tintColor = .r4(\.muted)
        expand.tintColor = .r4(\.muted)
        rule.backgroundColor = .r4(\.line)
    }
}
