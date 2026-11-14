import UIKit

/* uploaded files waiting for the next send */
final class ComposerStagedStrip: UIView {
    var remove: (String) -> Void = { _ in }
    var open: (StagedAttachment) -> Void = { _ in }
    var retry: (String) -> Void = { _ in }
    private var leading: NSLayoutConstraint?
    private let stack = UIStackView()
    private let scroll = UIScrollView()

    init() {
        super.init(frame: .zero)
        stack.spacing = 8
        stack.translatesAutoresizingMaskIntoConstraints = false
        scroll.showsHorizontalScrollIndicator = false
        scroll.addSubview(stack)
        scroll.pin(to: self, top: 0, bottom: 0, side: 0)
        NSLayoutConstraint.activate([
            stack.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor),
            stack.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor),
            stack.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor, constant: -12),
            scroll.heightAnchor.constraint(equalTo: scroll.contentLayoutGuide.heightAnchor),
        ])
        leading = stack.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor, constant: 46)
        leading?.isActive = true
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /* chip edge meets the text edge */
    func alignLeading(to inset: CGFloat) {
        leading?.constant = inset
    }

    func show(_ staged: [StagedAttachment]) {
        stack.arrangedSubviews.forEach { $0.removeFromSuperview() }
        isHidden = staged.isEmpty
        staged.forEach { stack.addArrangedSubview(chip($0)) }
    }

    private func chip(_ item: StagedAttachment) -> UIView {
        let thumb = UIImageView(image: item.thumbnail ?? (item.isImage ? LucideIcon.image : LucideIcon.file).image)
        let name = UILabel()
        let close = UIButton(type: .system)

        thumb.contentMode = item.thumbnail == nil ? .scaleAspectFit : .scaleAspectFill
        thumb.clipsToBounds = true
        thumb.tintColor = .r4(\.muted)
        thumb.layer.cornerRadius = 4
        name.text = item.name
        name.font = R4Font.ui(13, .regular, style: .footnote)
        name.textColor = .r4(\.muted)
        name.lineBreakMode = .byTruncatingMiddle
        name.widthAnchor.constraint(lessThanOrEqualToConstant: 140).isActive = true
        close.setImage(LucideIcon.close.image, for: .normal)
        close.tintColor = .r4(\.muted)
        close.accessibilityLabel = "Remove \(item.name)"
        close.addAction(UIAction { [weak self] _ in self?.remove(item.id) }, for: .touchUpInside)
        close.widthAnchor.constraint(equalToConstant: 32).isActive = true
        thumb.widthAnchor.constraint(equalToConstant: 28).isActive = true
        thumb.heightAnchor.constraint(equalToConstant: 28).isActive = true
        addUpload(item.phase, over: thumb)

        let row = UIStackView(arrangedSubviews: [thumb, name, close])
        let box = UIView()

        row.spacing = 6
        row.alignment = .center
        row.pin(to: box, top: 4, bottom: 4, side: 6)

        if case .failed = item.phase {
            addOpener(item, to: box, before: close) { [weak self] in self?.retry(item.id) }
        } else if item.isImage {
            addOpener(item, to: box, before: close) { [weak self] in self?.open(item) }
        }

        box.layer.borderWidth = 1 / UIScreen.main.scale
        box.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        box.layer.cornerRadius = R4Theme.radii.chip
        return box
    }

    private func addUpload(_ phase: UploadPhase, over thumb: UIImageView) {
        let badge = ChatUploadBadge()

        badge.translatesAutoresizingMaskIntoConstraints = false
        thumb.addSubview(badge)
        badge.pin(to: thumb, top: 0, bottom: 0, side: 0)
        badge.show(phase)
    }

    private func addOpener(_ item: StagedAttachment, to box: UIView, before close: UIView, action: @escaping () -> Void) {
        let button = UIButton(type: .custom)

        button.accessibilityLabel = "View \(item.name)"
        button.addAction(UIAction { _ in action() }, for: .touchUpInside)
        button.translatesAutoresizingMaskIntoConstraints = false
        box.addSubview(button)
        NSLayoutConstraint.activate([
            button.leadingAnchor.constraint(equalTo: box.leadingAnchor),
            button.topAnchor.constraint(equalTo: box.topAnchor),
            button.bottomAnchor.constraint(equalTo: box.bottomAnchor),
            button.trailingAnchor.constraint(equalTo: close.leadingAnchor),
        ])
    }
}
