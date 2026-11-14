import UIKit

/* one image: thumbnail first, full size only once active */
final class ChatGalleryPage: UIViewController, UIScrollViewDelegate {
    let index: Int
    var onZoom: (() -> Void)?

    private let item: GalleryItem
    private let loader: ChatGalleryLoader
    private let scroll = UIScrollView()
    private let picture = UIImageView()
    private let spinner = UIActivityIndicatorView(style: .medium)
    private let problem = UILabel()
    private var full: ChatGalleryPicture?
    private var loading: Task<Void, Never>?
    private var laidOutFor: CGSize = .zero

    init(item: GalleryItem, index: Int, loader: ChatGalleryLoader) {
        self.item = item
        self.index = index
        self.loader = loader
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    deinit {
        loading?.cancel()
    }

    var isAtFit: Bool {
        ChatGalleryFit.isAtFit(scroll.zoomScale)
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        buildScroll()
        buildNotices()
        showCurrent()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()

        guard laidOutFor != scroll.bounds.size else {
            return
        }

        laidOutFor = scroll.bounds.size
        layoutPicture()
    }

    func setPosition(count: Int) {
        picture.accessibilityLabel = ChatGalleryCount.label(name: item.name, index: index, count: count)
    }

    func activate() {
        guard full == nil, loading == nil else {
            return
        }

        problem.text = nil
        spinner.startAnimating()
        loading = Task { @MainActor [weak self] in
            guard let self else {
                return
            }

            do {
                let loaded = try await loader.full(item)

                guard !Task.isCancelled else {
                    return
                }

                show(loaded)
            } catch {
                guard !Task.isCancelled else {
                    return
                }

                fail(error)
            }
        }
    }

    /* drops the full picture; the thumbnail stays */
    func release() {
        loading?.cancel()
        loading = nil
        full = nil
        spinner.stopAnimating()
        scroll.setZoomScale(1, animated: false)
        showCurrent()
    }

    func viewForZooming(in scrollView: UIScrollView) -> UIView? {
        picture
    }

    func scrollViewDidZoom(_ scrollView: UIScrollView) {
        centre()
        onZoom?()
    }

    private func showCurrent() {
        picture.image = full?.image ?? loader.thumb(item)
        layoutPicture()
    }

    private func show(_ loaded: ChatGalleryPicture) {
        spinner.stopAnimating()
        loading = nil
        full = loaded
        showCurrent()
    }

    private func fail(_ error: Error) {
        spinner.stopAnimating()
        loading = nil
        problem.text = userMessage(for: error)
    }

    /* picture is exactly its fitted size, so zoom never shows blank */
    private func layoutPicture() {
        guard isViewLoaded, scroll.zoomScale == 1 else {
            return
        }

        let box = scroll.bounds.size
        let size = picture.image.map { ChatGalleryFit.fitted($0.size, in: box) } ?? .zero

        picture.frame = CGRect(origin: .zero, size: size)
        scroll.contentSize = size
        scroll.maximumZoomScale = max(ChatGalleryFit.maxZoom, actualWidthZoom)
        centre()
    }

    private var actualWidthZoom: CGFloat {
        ChatGalleryFit.actualWidthZoom(fitted: picture.frame.size, in: scroll.bounds.size)
    }

    private var isLong: Bool {
        let scale = UIScreen.main.scale
        let points = full.map { CGSize(width: $0.natural.width / scale, height: $0.natural.height / scale) }

        return points.map { ChatGalleryFit.isLong(natural: $0, in: scroll.bounds.size) } ?? false
    }

    private func centre() {
        let box = scroll.bounds.size
        let x = max(0, (box.width - scroll.contentSize.width) / 2)
        let y = max(0, (box.height - scroll.contentSize.height) / 2)

        scroll.contentInset = UIEdgeInsets(top: y, left: x, bottom: y, right: x)
    }

    @objc private func toggleZoom(_ tap: UITapGestureRecognizer) {
        guard picture.image != nil else {
            return
        }

        let target = ChatGalleryFit.nextZoom(current: scroll.zoomScale, long: isLong, actualWidth: actualWidthZoom)
        let animated = !UIAccessibility.isReduceMotionEnabled

        guard target > 1 else {
            return scroll.setZoomScale(1, animated: animated)
        }

        scroll.zoom(
            to: ChatGalleryFit.zoomRect(scale: target, centre: tap.location(in: picture), box: scroll.bounds.size, content: picture.bounds.size),
            animated: animated
        )
    }

    private func buildScroll() {
        scroll.frame = view.bounds
        scroll.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        scroll.delegate = self
        scroll.minimumZoomScale = 1
        scroll.contentInsetAdjustmentBehavior = .never
        scroll.showsVerticalScrollIndicator = false
        scroll.showsHorizontalScrollIndicator = false
        picture.contentMode = .scaleAspectFit
        picture.isAccessibilityElement = true
        picture.accessibilityTraits = .image
        scroll.addSubview(picture)
        view.addSubview(scroll)

        let twice = UITapGestureRecognizer(target: self, action: #selector(toggleZoom))

        twice.numberOfTapsRequired = 2
        scroll.addGestureRecognizer(twice)
    }

    private func buildNotices() {
        problem.font = R4Font.ui(14, .regular, style: .subheadline)
        problem.textColor = .r4(\.muted)
        problem.textAlignment = .center
        problem.numberOfLines = 0
        spinner.color = .r4(\.muted)

        for notice in [problem, spinner] {
            notice.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(notice)
            notice.centerYAnchor.constraint(equalTo: view.centerYAnchor).isActive = true
        }

        NSLayoutConstraint.activate([
            spinner.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            problem.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 24),
            problem.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -24),
        ])
    }
}
