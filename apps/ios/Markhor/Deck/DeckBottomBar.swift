import UIKit

/* search on the left, New chat on the right; search swaps in a field */
final class DeckBottomBar: UIView, UITextFieldDelegate {
    let search = UIButton(type: .system)
    let newChat = UIButton(type: .system)
    var onQuery: (String) -> Void = { _ in }
    private let searchPill = GlassSurface(.capsule)
    private let fieldPill = GlassSurface(.capsule)
    private let field = UITextField()
    private let close = UIButton(type: .system)
    private(set) var isSearching = false

    override init(frame: CGRect) {
        super.init(frame: frame)
        search.setImage(LucideIcon.search.image(size: 22), for: .normal)
        search.accessibilityLabel = "Search chats"
        newChat.accessibilityIdentifier = "new-chat"
        newChat.accessibilityLabel = "New chat"
        newChat.titleLabel?.adjustsFontForContentSizeCategory = true
        field.placeholder = "Search chats"
        field.returnKeyType = .search
        field.autocorrectionType = .no
        field.clearButtonMode = .never
        field.delegate = self
        field.font = R4Font.ui(16, .regular)
        field.adjustsFontForContentSizeCategory = true
        field.addAction(UIAction { [weak self] _ in self.map { $0.onQuery($0.field.text ?? "") } }, for: .editingChanged)
        close.setImage(LucideIcon.close.image(size: 18), for: .normal)
        close.accessibilityLabel = "Close search"
        search.addAction(UIAction { [weak self] _ in self?.setSearching(true) }, for: .touchUpInside)
        close.addAction(UIAction { [weak self] _ in self?.setSearching(false) }, for: .touchUpInside)
        buildFieldPill()
        searchPill.content.addSubview(search)
        search.frame = searchPill.bounds
        search.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        fieldPill.isHidden = true
        [searchPill, newChat, fieldPill].forEach(addSubview)
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (bar: DeckBottomBar, _) in
            bar.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var intrinsicContentSize: CGSize {
        CGSize(width: UIView.noIntrinsicMetric, height: GlassMetrics.pieceHeight(for: traitCollection.preferredContentSizeCategory))
    }

    override func layoutSubviews() {
        super.layoutSubviews()

        let side = bounds.height
        let edge = GlassMetrics.edgeInset + 4
        let fit = newChat.sizeThatFits(CGSize(width: bounds.width, height: side)).width

        searchPill.frame = CGRect(x: edge, y: 0, width: side, height: side)
        newChat.frame = CGRect(x: bounds.width - edge - fit, y: 0, width: fit, height: side)
        newChat.layer.cornerRadius = side / 2
        fieldPill.frame = CGRect(x: edge, y: 0, width: bounds.width - 2 * edge, height: side)
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let hit = super.hitTest(point, with: event)

        return hit === self ? nil : hit
    }

    func setSearching(_ on: Bool) {
        isSearching = on
        searchPill.isHidden = on
        newChat.isHidden = on
        fieldPill.isHidden = !on

        if on {
            field.becomeFirstResponder()
        } else {
            field.text = nil
            field.resignFirstResponder()
            onQuery("")
        }
    }

    func textFieldShouldReturn(_ textField: UITextField) -> Bool {
        textField.resignFirstResponder()
        return true
    }

    private func buildFieldPill() {
        let icon = UIImageView(image: LucideIcon.search.image(size: 18))

        icon.tintColor = .r4(\.muted)

        let row = UIStackView(arrangedSubviews: [icon, field, close])

        row.spacing = 10
        row.alignment = .center
        row.pin(to: fieldPill.content, top: 0, bottom: 0, side: 16)
        close.widthAnchor.constraint(equalToConstant: TapArea.minimum).isActive = true
        close.heightAnchor.constraint(equalToConstant: TapArea.minimum).isActive = true
    }

    private func recolor() {
        var config = UIButton.Configuration.plain()

        config.image = LucideIcon.plus.image(size: 18)
        config.imagePadding = 8
        config.contentInsets = NSDirectionalEdgeInsets(top: 0, leading: 18, bottom: 0, trailing: 22)
        config.baseForegroundColor = .r4(\.ground)
        config.attributedTitle = AttributedString("New chat", attributes: AttributeContainer([.font: R4Font.capped(16, .medium, style: .callout, limit: 20)]))
        newChat.configuration = config
        newChat.backgroundColor = .r4(\.text)
        search.tintColor = .r4(\.text)
        close.tintColor = .r4(\.muted)
        field.textColor = .r4(\.text)
        field.tintColor = .r4(\.accent)
        field.attributedPlaceholder = NSAttributedString(string: "Search chats", attributes: [.foregroundColor: UIColor.r4(\.faint)])
    }
}
