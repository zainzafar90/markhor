import UIKit

/* three fixed boxes; load only on screen */
final class ChatStepThumbsView: UIStackView {
    static let height: CGFloat = 28
    static let width: CGFloat = 37

    private(set) var files: [AttachmentView] = []
    private let more = UILabel()

    override init(frame: CGRect) {
        super.init(frame: frame)
        spacing = 4
        alignment = .center
        more.font = R4Font.ui(12, .regular, style: .caption1)
        more.textColor = .r4(\.muted)
        more.setContentHuggingPriority(.required, for: .horizontal)
    }

    required init(coder: NSCoder) {
        super.init(coder: coder)
    }

    func show(_ images: StepImages, actions: ChatRowActions) {
        arrangedSubviews.forEach { $0.removeFromSuperview() }
        files = images.shown
        isHidden = files.isEmpty

        for file in files {
            addArrangedSubview(ChatStepThumb(file: file, actions: actions))
        }

        if images.more > 0 {
            more.text = "+\(images.more)"
            addArrangedSubview(more)
        }
    }
}

final class ChatStepThumb: UIButton {
    private let file: AttachmentView
    private let actions: ChatRowActions
    private var loading: Task<Void, Never>?

    init(file: AttachmentView, actions: ChatRowActions) {
        self.file = file
        self.actions = actions
        super.init(frame: .zero)
        clipsToBounds = true
        backgroundColor = .r4(\.panel)
        layer.cornerRadius = 4
        imageView?.contentMode = .scaleAspectFill
        accessibilityLabel = "Open \(file.name)"
        translatesAutoresizingMaskIntoConstraints = false
        widthAnchor.constraint(equalToConstant: ChatStepThumbsView.width).isActive = true
        heightAnchor.constraint(equalToConstant: ChatStepThumbsView.height).isActive = true
        addAction(UIAction { [weak self] _ in self.map { $0.actions.openImage($0.file) } }, for: .touchUpInside)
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

        guard image(for: .normal) == nil, loading == nil else {
            return
        }

        loading = Task { @MainActor [weak self] in
            guard let self, let picture = await actions.thumbnail(file.attachmentId), !Task.isCancelled else {
                self?.loading = nil

                return
            }

            setImage(picture, for: .normal)
            loading = nil
        }
    }
}
