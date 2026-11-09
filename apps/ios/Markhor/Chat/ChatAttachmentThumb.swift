import UIKit

/* loads its picture only once the row is shown */
final class ChatAttachmentThumb: UIButton {
    private static let side: CGFloat = 96
    private var loading: Task<Void, Never>?

    init(file: AttachmentView, actions: ChatRowActions) {
        super.init(frame: .zero)
        configureLook(name: file.name)
        addAction(UIAction { _ in actions.openImage(file) }, for: .touchUpInside)
        loading = Task { @MainActor [weak self] in
            let image = await actions.thumbnail(file.attachmentId)

            guard let self, !Task.isCancelled, let image else {
                return
            }

            self.setImage(image, for: .normal)
            self.imageView?.contentMode = .scaleAspectFill
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    deinit {
        loading?.cancel()
    }

    private func configureLook(name: String) {
        setImage(LucideIcon.image.image, for: .normal)
        imageView?.contentMode = .center
        tintColor = .r4(\.muted)
        clipsToBounds = true
        backgroundColor = .r4(\.panel)
        layer.cornerRadius = R4Theme.radii.chip
        layer.borderWidth = 1 / UIScreen.main.scale
        layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        accessibilityLabel = "Open \(name)"
        translatesAutoresizingMaskIntoConstraints = false
        widthAnchor.constraint(equalToConstant: Self.side).isActive = true
        heightAnchor.constraint(equalToConstant: Self.side).isActive = true
    }
}
