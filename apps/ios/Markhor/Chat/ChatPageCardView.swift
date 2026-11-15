import UIKit

/* fixed height: nothing moves when the title or state changes */
final class ChatPageCardView: UIView {
    static let height: CGFloat = 72
    static let playHeight: CGFloat = 44

    private let file: FileCardFile
    private let key: String
    private let actions: ChatRowActions
    private let title = UILabel()
    private let meta = UILabel()
    private let mark = UIImageView()
    private let play = UIButton(type: .system)

    init(file: FileCardFile, actions: ChatRowActions) {
        self.file = file
        self.actions = actions
        key = actions.pageKey(file.path)
        super.init(frame: .zero)
        build()
        show()
        NotificationCenter.default.addObserver(self, selector: #selector(remembered(_:)), name: PageCardMemory.changed, object: nil)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatPageCardView, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    @objc private func remembered(_ note: Notification) {
        if (note.object as? String) == key {
            show()
        }
    }

    private func show() {
        let refused = PageCardMemory.isRefused(key)
        let playable = PagePlayerRules.canPlayHere

        title.text = PagePlayerRules.cardTitle(fileName: file.name, openedTitle: PageCardMemory.title(for: key))
        meta.text = refused ? "\(file.name) · \(PagePlayerRules.unavailableText)" : "\(file.name) · \(ChatFileCardRules.sizeText(file.size))"
        play.isEnabled = !refused && playable
        accessibilityLabel = "Page \(title.text ?? file.name), \(refused ? PagePlayerRules.unavailableText : "play")"

        if !playable {
            meta.text = PagePlayerRules.unsupportedText
            accessibilityLabel = "Page \(title.text ?? file.name), \(PagePlayerRules.unsupportedText)"
        }
    }

    private func build() {
        mark.image = UIImage(systemName: "play.rectangle")
        mark.contentMode = .center
        mark.setContentHuggingPriority(.required, for: .horizontal)
        mark.widthAnchor.constraint(equalToConstant: 40).isActive = true
        title.font = R4Font.ui(15, .semibold, style: .subheadline)
        title.lineBreakMode = .byTruncatingTail
        meta.font = R4Font.ui(12, .regular, style: .caption1)
        meta.lineBreakMode = .byTruncatingMiddle
        buildPlay()

        let words = UIStackView(arrangedSubviews: [title, meta])

        words.axis = .vertical
        words.spacing = 2

        let row = UIStackView(arrangedSubviews: [mark, words, play])

        row.spacing = 12
        row.alignment = .center
        row.pin(to: self, top: 0, bottom: 0, side: 12)
        heightAnchor.constraint(equalToConstant: Self.height).isActive = true
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.cornerRadius = R4Theme.radii.panel
        isAccessibilityElement = false
        recolor()
    }

    private func buildPlay() {
        var configuration = UIButton.Configuration.plain()

        configuration.title = "Play"
        configuration.image = UIImage(systemName: "play.fill")
        configuration.imagePadding = 6
        configuration.contentInsets = NSDirectionalEdgeInsets(top: 0, leading: 14, bottom: 0, trailing: 14)
        configuration.cornerStyle = .capsule
        play.configuration = configuration
        play.titleLabel?.font = R4Font.ui(14, .semibold, style: .subheadline)
        play.setContentHuggingPriority(.required, for: .horizontal)
        play.setContentCompressionResistancePriority(.required, for: .horizontal)
        play.heightAnchor.constraint(equalToConstant: Self.playHeight).isActive = true
        play.accessibilityLabel = "Play \(file.name)"
        play.addAction(UIAction { [weak self] _ in self.map { $0.actions.openPage($0.file.path) } }, for: .touchUpInside)
    }

    private func recolor() {
        backgroundColor = .r4(\.panel)
        layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        mark.tintColor = .r4(\.accent)
        title.textColor = .r4(\.text)
        meta.textColor = .r4(\.muted)
        play.tintColor = .r4(\.text)
        play.backgroundColor = .r4(\.raised)
        play.layer.cornerRadius = Self.playHeight / 2
    }
}
