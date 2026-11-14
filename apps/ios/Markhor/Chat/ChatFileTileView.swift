import UIKit

/* fixed box; loads only while on screen */
final class ChatFileTileView: UIView {
    private let file: FileCardFile
    private let actions: ChatRowActions
    private let box = UIButton(type: .custom)
    private let gone = UILabel()
    private var loading: Task<Void, Never>?
    private var failed = false

    init(file: FileCardFile, actions: ChatRowActions) {
        self.file = file
        self.actions = actions
        super.init(frame: .zero)
        buildBox()
        buildMeta()
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatFileTileView, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()

        guard window != nil else {
            loading?.cancel()
            loading = nil

            return
        }

        guard box.image(for: .normal) == nil, loading == nil, !failed else {
            return
        }

        load()
    }

    private func load() {
        guard ChatFileCardRules.loadsAsImage(file) else {
            return show(failed: true)
        }

        loading = Task { @MainActor [weak self] in
            guard let self else {
                return
            }

            let picture = await actions.projectThumbnail(file.path)

            loading = nil

            guard !Task.isCancelled else {
                return
            }

            guard let picture else {
                return show(failed: true)
            }

            box.setImage(picture, for: .normal)
            box.isEnabled = true
        }
    }

    private func show(failed next: Bool) {
        failed = next
        gone.isHidden = !next
        box.isEnabled = !next
    }

    private func buildBox() {
        box.clipsToBounds = true
        box.imageView?.contentMode = .scaleAspectFill
        box.contentHorizontalAlignment = .fill
        box.contentVerticalAlignment = .fill
        box.layer.cornerRadius = R4Theme.radii.panel
        box.layer.borderWidth = 1 / UIScreen.main.scale
        box.accessibilityLabel = "Open image \(file.name)"
        box.addAction(UIAction { [weak self] _ in self.map { $0.actions.openProjectImage($0.file.path, $0.file.name) } }, for: .touchUpInside)
        gone.text = "not available"
        gone.font = R4Font.ui(13, .regular, style: .footnote)
        gone.textAlignment = .center
        gone.isHidden = true
        gone.translatesAutoresizingMaskIntoConstraints = false
        box.addSubview(gone)
        NSLayoutConstraint.activate([
            gone.centerXAnchor.constraint(equalTo: box.centerXAnchor),
            gone.centerYAnchor.constraint(equalTo: box.centerYAnchor),
            box.widthAnchor.constraint(equalToConstant: ChatFileCardRules.tileSize.width),
            box.heightAnchor.constraint(equalToConstant: ChatFileCardRules.tileSize.height),
        ])
    }

    private func buildMeta() {
        let name = UILabel()
        let size = UILabel()

        name.text = file.name
        name.lineBreakMode = .byTruncatingMiddle
        size.text = ChatFileCardRules.sizeText(file.size)
        size.setContentHuggingPriority(.required, for: .horizontal)
        size.setContentCompressionResistancePriority(.required, for: .horizontal)

        for label in [name, size] {
            label.font = R4Font.ui(12, .regular, style: .caption1)
            label.textColor = .r4(\.muted)
        }

        let meta = UIStackView(arrangedSubviews: [name, size])

        meta.spacing = 8
        meta.isAccessibilityElement = false

        let column = UIStackView(arrangedSubviews: [box, meta])

        column.axis = .vertical
        column.spacing = 6
        column.alignment = .leading
        meta.widthAnchor.constraint(equalTo: box.widthAnchor).isActive = true
        column.pin(to: self, top: 0, bottom: 0, side: 0)
    }

    private func recolor() {
        box.backgroundColor = .r4(\.panel)
        box.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        gone.textColor = .r4(\.faint)
    }
}
