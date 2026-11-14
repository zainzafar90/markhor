import UIKit

/* full-screen gallery: swipe between the chat's loaded images */
final class ChatGalleryViewController: UIViewController {
    let items: [GalleryItem]
    let loader: ChatGalleryLoader
    let pager = UIPageViewController(
        transitionStyle: .scroll, navigationOrientation: .horizontal,
        options: [.interPageSpacing: 16]
    )
    let caption = ChatGalleryCaption()
    let pill = ChatGalleryPill()
    let close = ChatGalleryCloseButton()
    var swipes: [UISwipeGestureRecognizer] = []
    private(set) var index: Int
    private var pages: [Int: ChatGalleryPage] = [:]

    init(opening: GalleryOpening, loader: ChatGalleryLoader) {
        items = opening.items
        self.loader = loader
        index = min(Int(opening.start), max(opening.items.count - 1, 0))
        super.init(nibName: nil, bundle: nil)
        modalPresentationStyle = .fullScreen
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    var currentIsAtFit: Bool {
        pages[index]?.isAtFit ?? true
    }

    var chrome: [UIView] {
        [caption, pill, close]
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        buildPager()
        buildChrome()
        buildInput()
        settle(to: index, announce: false)
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        becomeFirstResponder()
    }

    override var canBecomeFirstResponder: Bool {
        true
    }

    func move(by step: Int) {
        let next = ChatGalleryCount.stepped(index, by: step, count: items.count)

        guard next != index, currentIsAtFit, let page = page(next) else {
            return
        }

        let direction: UIPageViewController.NavigationDirection = next > index ? .forward : .reverse

        if UIAccessibility.isReduceMotionEnabled {
            UIView.transition(with: pager.view, duration: 0.2, options: .transitionCrossDissolve) {
                self.pager.setViewControllers([page], direction: direction, animated: false)
            }
        } else {
            pager.setViewControllers([page], direction: direction, animated: true)
        }

        settle(to: next, announce: true)
    }

    func settle(to next: Int, announce: Bool) {
        index = next

        for (held, page) in Array(pages) where !ChatGalleryCount.keepsFull(held, current: next) {
            page.release()
            pages[held] = nil
        }

        pages[next]?.activate()
        pill.show(index: next, count: items.count)
        caption.text = items.indices.contains(next) ? items[next].name : nil
        updatePaging()

        if announce {
            UIAccessibility.post(notification: .pageScrolled, argument: ChatGalleryCount.announcement(index: next, count: items.count))
        }
    }

    func page(_ at: Int) -> ChatGalleryPage? {
        guard items.indices.contains(at) else {
            return nil
        }

        if let held = pages[at] {
            return held
        }

        let page = ChatGalleryPage(item: items[at], index: at, loader: loader)

        page.setPosition(count: items.count)
        page.onZoom = { [weak self] in self?.updatePaging() }
        pages[at] = page

        return page
    }

    /* paging only at fit; Reduce Motion swaps slide for dissolve */
    func updatePaging() {
        let reduce = UIAccessibility.isReduceMotionEnabled

        pager.view.subviews.compactMap { $0 as? UIScrollView }.forEach {
            $0.isScrollEnabled = currentIsAtFit && !reduce
            $0.isDirectionalLockEnabled = true
        }
        swipes.forEach { $0.isEnabled = currentIsAtFit && reduce }
    }

    private func buildPager() {
        addChild(pager)
        pager.view.frame = view.bounds
        pager.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(pager.view)
        pager.didMove(toParent: self)
        pager.dataSource = self
        pager.delegate = self

        if let first = page(index) {
            pager.setViewControllers([first], direction: .forward, animated: false)
        }
    }
}

extension ChatGalleryViewController: UIPageViewControllerDataSource, UIPageViewControllerDelegate {
    func pageViewController(_ pager: UIPageViewController, viewControllerBefore viewController: UIViewController) -> UIViewController? {
        (viewController as? ChatGalleryPage).flatMap { page($0.index - 1) }
    }

    func pageViewController(_ pager: UIPageViewController, viewControllerAfter viewController: UIViewController) -> UIViewController? {
        (viewController as? ChatGalleryPage).flatMap { page($0.index + 1) }
    }

    func pageViewController(
        _ pager: UIPageViewController, didFinishAnimating finished: Bool,
        previousViewControllers: [UIViewController], transitionCompleted completed: Bool
    ) {
        guard completed, let shown = pager.viewControllers?.first as? ChatGalleryPage else {
            return
        }

        settle(to: shown.index, announce: true)
    }
}
