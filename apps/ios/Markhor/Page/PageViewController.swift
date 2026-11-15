import UIKit
import WebKit

struct PageLoader {
    var open: () async throws -> PageLink
    var renew: (String) async throws -> UInt64
}

/* full screen; the web view lives and dies with this controller */
final class PageViewController: UIViewController {
    let path: String
    let fileName: String
    let memoryKey: String
    let loader: PageLoader
    let demoHTML: String?
    let chrome = PageChromeView()
    private let status = PageStatusView()
    let coordinator: PageWebCoordinator
    var web: WKWebView?
    var link: PageLink?
    var work: Task<Void, Never>?
    var renewal: Task<Void, Never>?
    var retriedExpiry = false
    var rulesFor: String?
    private(set) var state = PageState.loading
    var baseline = PageReloadSignal(shows: 0, runEnds: 0)

    /* demoHTML is set only by the demo flag */
    init(path: String, memoryKey: String, loader: PageLoader, demoHTML: String?) {
        let fileName = path.split(separator: "/").last.map(String.init) ?? path

        self.path = path
        self.fileName = fileName
        self.memoryKey = memoryKey
        self.loader = loader
        self.demoHTML = demoHTML
        coordinator = PageWebCoordinator(allowedURL: Self.blank, fileName: fileName)
        super.init(nibName: nil, bundle: nil)
        modalPresentationStyle = .fullScreen
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    static let blank = URL(string: "about:blank") ?? URL(fileURLWithPath: "/")

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .r4(\.ground)
        build()
        wire()
        chrome.show(title: PagePlayerRules.cardTitle(fileName: fileName, openedTitle: PageCardMemory.title(for: memoryKey)))
        show(.loading)
        openLink()
    }

    func reload(quietly: Bool = false) {
        guard let link else {
            return openLink()
        }

        if !(quietly && state == .playing) {
            show(.loading)
        }

        load(link)
    }

    /* the agent changed the file or showed it again */
    func contentMayHaveChanged(_ now: PageReloadSignal) {
        let changed = PagePlayerRules.reloads(from: baseline, to: now)

        baseline = now

        if changed, link != nil {
            reload(quietly: true)
        }
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)

        if isBeingDismissed {
            teardown()
        }
    }

    func close() {
        teardown()
        presentingViewController?.dismiss(animated: true)
    }

    private func teardown() {
        work?.cancel()
        renewal?.cancel()
        web?.stopLoading()
        web?.navigationDelegate = nil
        web?.uiDelegate = nil
        web?.removeFromSuperview()
        web = nil
    }

    func show(_ next: PageState) {
        state = next
        status.show(next)
        UIAccessibility.post(notification: .screenChanged, argument: nil)
    }

    private func build() {
        let page = PageWebViewFactory.make(navigation: coordinator, ui: coordinator)

        web = page
        PageLayout.pin(chrome: chrome, page: page, status: status, in: view)
    }

    private func wire() {
        chrome.close.addAction(UIAction { [weak self] _ in self?.close() }, for: .touchUpInside)
        chrome.reload.addAction(UIAction { [weak self] _ in self?.reload() }, for: .touchUpInside)
        status.retry.addAction(UIAction { [weak self] _ in self?.reload() }, for: .touchUpInside)
        coordinator.onFinished = { [weak self] in
            self?.retriedExpiry = false
            self?.show(.playing)
        }
        coordinator.onStopped = { [weak self] in self?.show(.stopped($0)) }
        coordinator.onExpired = { [weak self] in self?.expired() }
        coordinator.onAsk = { [weak self] in self?.askBeforeLeaving(to: $0) }
        coordinator.present = { [weak self] in self?.presentIfFree($0) ?? false }
    }
}
