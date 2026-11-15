import XCTest
@testable import Markhor

private func url(_ text: String) -> URL {
    URL(string: text) ?? URL(fileURLWithPath: "/missing")
}

final class PageNavigationRulesTests: XCTestCase {
    private let link = url("https://mac.ts.net/page/0123456789abcdef0123456789abcdef")
    private let content = url("https://mac.ts.net/page/0123456789abcdef0123456789abcdef/content")
    private let ticket = "?t=fedcba9876543210fedcba9876543210"

    private func decide(_ target: String, _ kind: PageNavigationKind = .other, main: Bool) -> PageNavigationDecision {
        PageNavigationRules.decide(current: link, target: URL(string: target), kind: kind, isMainFrame: main)
    }

    func testTheMainFrameLoadsOnlyTheLinkItself() {
        XCTAssertEqual(decide(link.absoluteString, main: true), .allow)
        XCTAssertEqual(decide(link.absoluteString + "#top", .reload, main: true), .allow)
        XCTAssertEqual(decide(content.absoluteString, main: true), .cancel)
        XCTAssertEqual(decide("https://mac.ts.net/", main: true), .cancel)
    }

    func testTheWrappersChildMayLoadOnlyTheContent() {
        XCTAssertEqual(decide(content.absoluteString + ticket, main: false), .allow)
        XCTAssertEqual(decide(content.absoluteString + ticket + "#a", main: false), .allow)

        for target in [
            link.absoluteString,
            content.absoluteString,
            content.absoluteString + "?t=",
            content.absoluteString + "?t=XYZ",
            content.absoluteString + "?t=FEDCBA",
            content.absoluteString + ticket + "&x=1",
            content.absoluteString + "?still=1",
            content.absoluteString + "?still=1&" + ticket.dropFirst(),
            link.absoluteString + ticket,
            "https://mac.ts.net/page/ffffffffffffffffffffffffffffffff/content",
            "https://mac.ts.net/",
            "https://mac.ts.net/v1/environment",
            "https://other.ts.net/page/0123456789abcdef0123456789abcdef/content",
            "http://mac.ts.net/page/0123456789abcdef0123456789abcdef/content",
            "https://example.com/?data=secret",
            "about:blank",
        ] {
            XCTAssertEqual(decide(target, main: false), .cancel, target)
        }
    }

    func testScriptedLeavesCancelAndATappedLinkAsksFirst() {
        XCTAssertEqual(decide("https://example.com/?data=x", .other, main: false), .cancel)
        XCTAssertEqual(decide("https://example.com/?data=x", .form, main: false), .cancel)
        XCTAssertEqual(decide("https://example.com/", .link, main: false), .ask)
        XCTAssertEqual(decide("https://example.com/", .link, main: true), .ask)
        XCTAssertEqual(decide("markhor://chat/x", .link, main: true), .cancel)
        XCTAssertEqual(decide(content.absoluteString + ticket, .form, main: false), .cancel)
    }

    func testOnlyALinkPathHasAContentChild() {
        XCTAssertEqual(PageNavigationRules.contentURL(of: link), content)
        XCTAssertNil(PageNavigationRules.contentURL(of: content))
        XCTAssertNil(PageNavigationRules.contentURL(of: url("about:blank")))
        XCTAssertNil(PageNavigationRules.contentURL(of: url("https://mac.ts.net/page/")))
        XCTAssertNil(PageNavigationRules.contentURL(of: url("https://mac.ts.net/x/page/a")))
    }

    func testPagesPlayOnlyWhereThePickerCanBeRefused() {
        let version = { (major: Int, minor: Int) in
            OperatingSystemVersion(majorVersion: major, minorVersion: minor, patchVersion: 0)
        }

        XCTAssertFalse(PagePlayerRules.canPlay(on: version(17, 0)))
        XCTAssertFalse(PagePlayerRules.canPlay(on: version(17, 7)))
        XCTAssertFalse(PagePlayerRules.canPlay(on: version(18, 3)))
        XCTAssertTrue(PagePlayerRules.canPlay(on: version(18, 4)))
        XCTAssertTrue(PagePlayerRules.canPlay(on: version(19, 0)))
        XCTAssertTrue(PagePlayerRules.canPlay(on: version(26, 0)))
        XCTAssertEqual(PagePlayerRules.unsupportedText, "Playing pages needs iOS 18.4")
    }
}
