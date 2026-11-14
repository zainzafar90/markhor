import XCTest
@testable import Markhor

final class PageNavigationRulesTests: XCTestCase {
    private let current = URL(string: "https://mac.ts.net/page/abc")!

    private func decide(_ target: String?, _ kind: PageNavigationKind, main: Bool = true) -> PageNavigationDecision {
        PageNavigationRules.decide(current: current, target: target.flatMap(URL.init(string:)), kind: kind, isMainFrame: main)
    }

    func testTheInitialLoadAndReloadsOfThePageAreAllowed() {
        XCTAssertEqual(decide("https://mac.ts.net/page/abc", .other), .allow)
        XCTAssertEqual(decide("https://mac.ts.net/page/abc", .reload), .allow)
    }

    func testSameDocumentJumpsAreAllowed() {
        XCTAssertEqual(decide("https://mac.ts.net/page/abc#section", .link), .allow)
        XCTAssertEqual(decide("https://mac.ts.net/page/abc#a", .other), .allow)
    }

    func testATappedWebLinkElsewhereAsksFirst() {
        XCTAssertEqual(decide("https://example.com/docs", .link), .ask)
        XCTAssertEqual(decide("http://example.com", .link), .ask)
        XCTAssertEqual(decide("https://mac.ts.net/v1/environment", .link), .ask)
    }

    func testEverythingElseIsCancelledSilently() {
        XCTAssertEqual(decide("https://example.com", .other), .cancel)
        XCTAssertEqual(decide("https://example.com", .reload), .cancel)
        XCTAssertEqual(decide("mailto:a@b.test", .link), .cancel)
        XCTAssertEqual(decide("tel:123", .link), .cancel)
        XCTAssertEqual(decide("file:///etc/hosts", .link), .cancel)
        XCTAssertEqual(decide("javascript:alert(1)", .link), .cancel)
        XCTAssertEqual(decide("data:text/html,hi", .link), .cancel)
        XCTAssertEqual(decide("https://example.com", .form), .cancel)
        XCTAssertEqual(decide("https://mac.ts.net/page/abc", .form), .cancel)
        XCTAssertEqual(decide(nil, .link), .cancel)
    }

    func testSubFramesAreCancelledUnlessSameDocument() {
        XCTAssertEqual(decide("https://example.com", .link, main: false), .cancel)
        XCTAssertEqual(decide("https://example.com", .other, main: false), .cancel)
        XCTAssertEqual(decide("https://mac.ts.net/page/abc#x", .other, main: false), .allow)
    }

    func testAQueryOrPathChangeIsNotSameDocument() {
        XCTAssertEqual(decide("https://mac.ts.net/page/abc?x=1", .other), .cancel)
        XCTAssertEqual(decide("https://mac.ts.net/page/abd", .other), .cancel)
        XCTAssertEqual(decide("https://mac.ts.net:8443/page/abc", .other), .cancel)
    }

    func testNavigationTypesMapToKinds() {
        XCTAssertEqual(PageNavigationRules.kind(of: .linkActivated), .link)
        XCTAssertEqual(PageNavigationRules.kind(of: .formSubmitted), .form)
        XCTAssertEqual(PageNavigationRules.kind(of: .formResubmitted), .form)
        XCTAssertEqual(PageNavigationRules.kind(of: .reload), .reload)
        XCTAssertEqual(PageNavigationRules.kind(of: .other), .other)
        XCTAssertEqual(PageNavigationRules.kind(of: .backForward), .other)
    }

    func testTheDemoBlankPageAllowsItsOwnLoad() {
        let blank = URL(string: "about:blank")!

        XCTAssertEqual(PageNavigationRules.decide(current: blank, target: blank, kind: .other, isMainFrame: true), .allow)
    }
}
