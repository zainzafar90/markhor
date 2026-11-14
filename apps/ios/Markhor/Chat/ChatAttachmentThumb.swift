import UIKit

/* loads its picture only once the row is shown */
final class ChatAttachmentThumb: UIButton {
    private let shape = CAShapeLayer()
    private var outline: UIRectCorner = []
    private var radius: CGFloat = 0
    private var loading: Task<Void, Never>?

    init(file: AttachmentView, actions: ChatRowActions, hidden: Int = 0) {
        super.init(frame: .zero)
        configureLook(name: file.name)
        addUpload(file.upload)
        addMore(hidden)
        addAction(UIAction { _ in
            if case .failed = file.upload {
                actions.retryUpload(file.attachmentId)
            } else {
                actions.openImage(file)
            }
        }, for: .touchUpInside)

        /* a cached copy paints now, so a swap never blinks */
        if let cached = actions.cachedThumbnail(file.attachmentId) {
            paint(cached)

            return
        }

        loading = Task { @MainActor [weak self] in
            let image = await actions.thumbnail(file.attachmentId)

            guard let self, !Task.isCancelled, let image else {
                return
            }

            self.paint(image)
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    deinit {
        loading?.cancel()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        shape.path = ChatImageGridCorners.path(in: bounds, outline: outline, radius: radius)
    }

    func round(outline: UIRectCorner, radius: CGFloat) {
        self.outline = outline
        self.radius = radius
        setNeedsLayout()
    }

    private func paint(_ image: UIImage) {
        setImage(image, for: .normal)
        imageView?.contentMode = .scaleAspectFill
    }

    private func addUpload(_ phase: UploadPhase) {
        let badge = ChatUploadBadge()

        add(badge)
        badge.show(phase)
    }

    /* dimmed picture with hidden count */
    private func addMore(_ hidden: Int) {
        guard hidden > 0 else {
            return
        }

        let dim = UIView()
        let label = UILabel()

        dim.isUserInteractionEnabled = false
        dim.backgroundColor = UIColor.r4(\.ground).withAlphaComponent(0.6)
        label.text = "+\(hidden)"
        label.font = R4Font.ui(20, .medium, style: .title3)
        label.textColor = .r4(\.text)
        label.translatesAutoresizingMaskIntoConstraints = false
        dim.addSubview(label)
        label.centerXAnchor.constraint(equalTo: dim.centerXAnchor).isActive = true
        label.centerYAnchor.constraint(equalTo: dim.centerYAnchor).isActive = true
        add(dim)
        accessibilityLabel = "\(accessibilityLabel ?? ""), and \(hidden) more"
    }

    private func add(_ overlay: UIView) {
        overlay.translatesAutoresizingMaskIntoConstraints = false
        addSubview(overlay)
        NSLayoutConstraint.activate([
            overlay.leadingAnchor.constraint(equalTo: leadingAnchor),
            overlay.trailingAnchor.constraint(equalTo: trailingAnchor),
            overlay.topAnchor.constraint(equalTo: topAnchor),
            overlay.bottomAnchor.constraint(equalTo: bottomAnchor),
        ])
    }

    private func configureLook(name: String) {
        setImage(LucideIcon.image.image, for: .normal)
        imageView?.contentMode = .center
        tintColor = .r4(\.muted)
        contentHorizontalAlignment = .fill
        contentVerticalAlignment = .fill
        backgroundColor = .r4(\.panel)
        layer.mask = shape
        accessibilityLabel = "Open \(name)"
    }
}
