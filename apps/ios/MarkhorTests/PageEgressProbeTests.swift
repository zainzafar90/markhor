import WebKit
import XCTest
@testable import Markhor

private final class ProbeReport: NSObject, WKScriptMessageHandler {
    var text: String?

    func userContentController(_ controller: WKUserContentController, didReceive message: WKScriptMessage) {
        text = message.body as? String
    }
}

/* opt-in: TEST_RUNNER_MARKHOR_PAGE_PROBE_URL, fixtures/page-hostile.html */
@MainActor
final class PageEgressProbeTests: XCTestCase {
    private let reporter = """
    setTimeout(() => {
      if (window.__probe) { webkit.messageHandlers.probe.postMessage(JSON.stringify(window.__probe)); }
    }, 6000);
    """

    func testTheHostilePageAgainstARealServer() async throws {
        guard let page = ProcessInfo.processInfo.environment["MARKHOR_PAGE_PROBE_URL"], let url = URL(string: page) else {
            throw XCTSkip("needs a live page link")
        }

        let coordinator = PageWebCoordinator(allowedURL: url, fileName: "page-hostile.html")
        let web = PageWebViewFactory.make(navigation: coordinator, ui: coordinator)
        let report = ProbeReport()
        let content = web.configuration.userContentController
        let bare = ProcessInfo.processInfo.environment["MARKHOR_PAGE_PROBE_BARE"] != nil

        if bare {
            content.removeAllUserScripts()
        }

        content.add(report, contentWorld: .page, name: "probe")
        content.addUserScript(WKUserScript(source: reporter, injectionTime: .atDocumentEnd, forMainFrameOnly: false, in: .page))
        web.frame = CGRect(x: 0, y: 0, width: 390, height: 800)
        UIApplication.shared.connectedScenes.compactMap { ($0 as? UIWindowScene)?.windows.first }.first?.addSubview(web)

        if !bare {
            try await PageContentRules.install(on: web, pageURL: page)
        }

        web.load(PageWebViewFactory.request(for: url))

        for _ in 0..<60 where report.text == nil {
            try await Task.sleep(nanoseconds: 250_000_000)
        }

        web.removeFromSuperview()
        print("PAGE-PROBE \(report.text ?? "no report")")
        XCTAssertNotNil(report.text)
    }
}
