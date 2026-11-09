import UIKit

/* full-screen image; pinch or double-tap to zoom */
final class ChatImageViewController: UIViewController, UIScrollViewDelegate {
    private let name: String
    private let load: () async throws -> UIImage
    private let scroll = UIScrollView()
    private let picture = UIImageView()
    private let spinner = UIActivityIndicatorView(style: .medium)
    private let problem = UILabel()
    private var loading: Task<Void, Never>?

    init(name: String, load: @escaping () async throws -> UIImage) {
        self.name = name
        self.load = load
        super.init(nibName: nil, bundle: nil)
        modalPresentationStyle = .fullScreen
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        buildScroll()
        buildClose()
        problem.font = R4Font.ui(14, .regular, style: .subheadline)
        problem.textColor = .r4(\.muted)
        problem.textAlignment = .center
        problem.numberOfLines = 0
        problem.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(problem)
        spinner.color = .r4(\.muted)
        spinner.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(spinner)
        NSLayoutConstraint.activate([
            spinner.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            spinner.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            problem.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            problem.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 24),
            problem.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -24),
        ])
        start()
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)

        if isBeingDismissed {
            loading?.cancel()
        }
    }

    func viewForZooming(in scrollView: UIScrollView) -> UIView? {
        picture
    }

    private func start() {
        spinner.startAnimating()
        loading = Task { @MainActor [weak self] in
            guard let self else {
                return
            }

            do {
                let image = try await load()

                guard !Task.isCancelled else {
                    return
                }

                show(image)
            } catch {
                spinner.stopAnimating()
                problem.text = userMessage(for: error)
            }
        }
    }

    private func show(_ image: UIImage) {
        spinner.stopAnimating()
        picture.image = image
        picture.frame = scroll.bounds
        scroll.zoomScale = 1
    }

    private func buildScroll() {
        scroll.frame = view.bounds
        scroll.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        scroll.delegate = self
        scroll.minimumZoomScale = 1
        scroll.maximumZoomScale = 4
        scroll.showsVerticalScrollIndicator = false
        scroll.showsHorizontalScrollIndicator = false
        picture.contentMode = .scaleAspectFit
        picture.frame = scroll.bounds
        picture.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        picture.isAccessibilityElement = true
        picture.accessibilityLabel = name
        scroll.addSubview(picture)
        view.addSubview(scroll)

        let twice = UITapGestureRecognizer(target: self, action: #selector(toggleZoom))

        twice.numberOfTapsRequired = 2
        scroll.addGestureRecognizer(twice)
    }

    private func buildClose() {
        let close = UIButton(type: .system)

        close.setImage(LucideIcon.close.image, for: .normal)
        close.tintColor = .r4(\.text)
        close.accessibilityLabel = "Close"
        close.addAction(UIAction { [weak self] _ in self?.dismiss(animated: true) }, for: .touchUpInside)
        close.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(close)
        NSLayoutConstraint.activate([
            close.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 4),
            close.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -8),
            close.widthAnchor.constraint(equalToConstant: 44),
            close.heightAnchor.constraint(equalToConstant: 44),
        ])
    }

    @objc private func toggleZoom() {
        scroll.setZoomScale(scroll.zoomScale > 1 ? 1 : 2.5, animated: true)
    }
}
