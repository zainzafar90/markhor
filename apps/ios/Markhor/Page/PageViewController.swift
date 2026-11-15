import UIKit
import WebKit

struct PageLoader {
    var open: () async throws -> PageLink
    var renew: (String) async throws -> UInt64
}

/* full screen; the web view lives and dies with this controller */
final class PageViewController: UIViewController {
    let path: String
    private let fileName: String
    private let memoryKey: String
    private let loader: PageLoader
    private let demoHTML: String?
    private let chrome = PageChromeView()
    private let status = PageStatusView()
    private let coordinator: PageWebCoordinator
    private var web: WKWebView?
    private var link: PageLink?
    private var work: Task<Void, Never>?
    private var renewal: Task<Void, Never>?
    private var retriedExpiry = false
    private var rulesFor: String?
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

    private static let blank = URL(string: "about:blank") ?? URL(fileURLWithPath: "/")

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

    private func show(_ next: PageState) {
        state = next
        status.show(next)
        UIAccessibility.post(notification: .screenChanged, argument: nil)
    }

    private func openLink() {
        guard PagePlayerRules.canPlayHere else {
            return show(.unsupported)
        }

        work?.cancel()
        show(.loading)
        work = Task { [weak self] in
            guard let self else {
                return
            }

            do {
                let opened = try await loader.open()

                guard !Task.isCancelled else {
                    return
                }

                PageCardMemory.remember(title: opened.title, for: memoryKey)
                chrome.show(title: PagePlayerRules.cardTitle(fileName: fileName, openedTitle: opened.title))
                link = opened
                load(opened)
                armRenewal(opened)
            } catch {
                guard !Task.isCancelled else {
                    return
                }

                refuse(PagePlayerRules.outcome(for: error))
            }
        }
    }

    private func refuse(_ outcome: PageState) {
        if outcome == .unavailable {
            PageCardMemory.markRefused(memoryKey)
        }

        show(outcome)
    }

    private func load(_ opened: PageLink) {
        coordinator.beginLoad()

        if let demoHTML {
            coordinator.allowedURL = Self.blank
            web?.loadHTMLString(demoHTML, baseURL: nil)

            return
        }

        guard let url = URL(string: opened.url), let web else {
            return refuse(.stopped(PagePlayerRules.stoppedText))
        }

        coordinator.allowedURL = url

        guard rulesFor == opened.url else {
            return prepare(web, opened.url)
        }

        web.load(PageWebViewFactory.request(for: url))
    }

    /* nothing loads until the rule list is in */
    private func prepare(_ web: WKWebView, _ pageURL: String) {
        work = Task { [weak self] in
            do {
                try await PageContentRules.install(on: web, pageURL: pageURL)
            } catch {
                self?.refuse(.stopped(PageContentRules.failedText))

                return
            }

            guard !Task.isCancelled, let self, let link else {
                return
            }

            rulesFor = pageURL
            load(link)
        }
    }

    private func armRenewal(_ opened: PageLink) {
        renewal?.cancel()
        renewal = Task { [weak self] in
            try? await Task.sleep(nanoseconds: UInt64(PagePlayerRules.renewDelay(expiresIn: opened.expiresInSecs) * 1_000_000_000))

            guard !Task.isCancelled, let self else {
                return
            }

            _ = try? await loader.renew(opened.linkId)
        }
    }

    private func expired() {
        guard !retriedExpiry else {
            return refuse(.unavailable)
        }

        retriedExpiry = true
        link = nil
        openLink()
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
