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
        XCTAssertTrue(configuration.userContentController.userScripts.isEmpty)
        XCTAssertFalse(configuration.preferences.javaScriptCanOpenWindowsAutomatically)
        XCTAssertFalse(view.allowsLinkPreview)
        XCTAssertFalse(view.allowsBackForwardNavigationGestures)
        XCTAssertFalse(configuration.limitsNavigationsToAppBoundDomains)
        XCTAssertTrue(configuration.defaultWebpagePreferences.allowsContentJavaScript)
        XCTAssertTrue(configuration.allowsInlineMediaPlayback)
        XCTAssertTrue(configuration.dataDetectorTypes.isEmpty)
        XCTAssertFalse(view.isInspectable)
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
}
