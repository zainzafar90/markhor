import WebKit
import XCTest
@testable import Markhor

@MainActor
final class PageWebViewFactoryTests: XCTestCase {
    private func made() -> (WKWebView, PageWebCoordinator) {
        let coordinator = PageWebCoordinator(allowedURL: URL(string: "https://mac.ts.net/page/a")!, fileName: "a.html")

        return (PageWebViewFactory.make(navigation: coordinator, ui: coordinator), coordinator)
    }

    func testTheConfigurationIsTheWall() {
        let (view, _) = made()
        let configuration = view.configuration

        XCTAssertFalse(configuration.websiteDataStore.isPersistent)
        XCTAssertEqual(configuration.userContentController.userScripts.map(\.source), [PageRtcGuard.source, PageTouchScript.source])
        XCTAssertFalse(configuration.preferences.javaScriptCanOpenWindowsAutomatically)
        XCTAssertFalse(view.allowsLinkPreview)
        XCTAssertFalse(view.allowsBackForwardNavigationGestures)
        XCTAssertFalse(configuration.limitsNavigationsToAppBoundDomains)
        XCTAssertTrue(configuration.defaultWebpagePreferences.allowsContentJavaScript)
        XCTAssertTrue(configuration.allowsInlineMediaPlayback)
        XCTAssertTrue(configuration.dataDetectorTypes.isEmpty)
        XCTAssertFalse(view.isInspectable)
    }

    func testQuickTapsAreNotTakenAsADoubleTapZoom() async throws {
        let (view, _) = made()

        view.navigationDelegate = nil
        view.loadHTMLString("<!doctype html><html style=\"color: red\"><button>Pulse</button></html>", baseURL: nil)

        let probe = "document.querySelector('button') ? [getComputedStyle(document.documentElement).touchAction, document.documentElement.style.color].join() : ''"
        var style = ""

        for _ in 0..<60 where style.isEmpty {
            try await Task.sleep(nanoseconds: 50_000_000)
            style = (try? await view.evaluateJavaScript(probe) as? String) ?? ""
        }

        XCTAssertEqual(style, "manipulation,red")
    }

    func testNoSchemeHandlersAreRegistered() {
        let (view, _) = made()

        for scheme in ["markhor", "http", "https", "file", "blob"] {
            XCTAssertNil(view.configuration.urlSchemeHandler(forURLScheme: scheme), scheme)
        }
    }

    func testTheCoordinatorIsBothDelegates() {
        let (view, coordinator) = made()

        XCTAssertTrue(view.navigationDelegate === coordinator)
        XCTAssertTrue(view.uiDelegate === coordinator)
    }

    func testEachViewGetsItsOwnEmptyDataStore() {
        let (first, _) = made()
        let (second, _) = made()

        XCTAssertFalse(first.configuration.websiteDataStore === second.configuration.websiteDataStore)
    }

    func testTheRequestCarriesNoAuthorizationAndNoCookies() {
        let request = PageWebViewFactory.request(for: URL(string: "https://mac.ts.net/page/a")!)

        XCTAssertNil(request.value(forHTTPHeaderField: "Authorization"))
        XCTAssertNil(request.allHTTPHeaderFields?["Cookie"])
        XCTAssertFalse(request.httpShouldHandleCookies)
        XCTAssertEqual(request.cachePolicy, .reloadIgnoringLocalCacheData)
        XCTAssertEqual(request.httpMethod, "GET")
    }

    func testTheRtcGuardRunsFirstInEveryFrameOfThePageWorld() {
        let (view, _) = made()
        let guardScript = view.configuration.userContentController.userScripts.first

        XCTAssertEqual(guardScript?.injectionTime, .atDocumentStart)
        XCTAssertEqual(guardScript?.isForMainFrameOnly, false)

        for name in ["RTCPeerConnection", "webkitRTCPeerConnection", "RTCDataChannel"] {
            XCTAssertTrue(PageRtcGuard.source.contains("\"\(name)\""), name)
        }
    }

    func testTheRuleListCompilesForAPageLinkAndRefusesAnythingElse() async throws {
        let (view, _) = made()

        try await PageContentRules.install(on: view, pageURL: "http://127.0.0.1:7420/page/0123456789abcdef0123456789abcdef")

        do {
            try await PageContentRules.install(on: view, pageURL: "http://127.0.0.1:7420/v1/environment")
            XCTFail("a non-page URL must not get a rule list")
        } catch {}
    }
}
