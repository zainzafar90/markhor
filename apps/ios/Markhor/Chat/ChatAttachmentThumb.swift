import UIKit

/* loads its picture only once the row is shown */
final class ChatAttachmentThumb: UIButton {
    private static let side: CGFloat = 96
    private var loading: Task<Void, Never>?

    init(file: AttachmentView, actions: ChatRowActions) {
        super.init(frame: .zero)
        configureLook(name: file.name)
        addUpload(file.upload)
        addAction(UIAction { _ in
            if case .failed = file.upload {
                actions.retryUpload(file.attachmentId)
            } else {
                actions.openImage(file)
            }
        }, for: .touchUpInside)

        /* a cached copy paints now, so a swap never blinks */
        if let cached = actions.cachedThumbnail(file.attachmentId) {
            setImage(cached, for: .normal)
            imageView?.contentMode = .scaleAspectFill

            return
        }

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

    private func addUpload(_ phase: UploadPhase) {
        let badge = ChatUploadBadge()

        badge.translatesAutoresizingMaskIntoConstraints = false
        addSubview(badge)
        NSLayoutConstraint.activate([
            badge.leadingAnchor.constraint(equalTo: leadingAnchor),
            badge.trailingAnchor.constraint(equalTo: trailingAnchor),
            badge.topAnchor.constraint(equalTo: topAnchor),
            badge.bottomAnchor.constraint(equalTo: bottomAnchor),
        ])
        badge.show(phase)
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
