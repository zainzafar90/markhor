import XCTest
@testable import Markhor

final class PagePlayerRulesTests: XCTestCase {
    func testTheLinkIsRenewedTwoMinutesBeforeItEnds() {
        XCTAssertEqual(PagePlayerRules.renewDelay(expiresIn: 600), 480)
        XCTAssertEqual(PagePlayerRules.renewDelay(expiresIn: 90), 1)
        XCTAssertEqual(PagePlayerRules.renewDelay(expiresIn: 0), 1)
    }

    func testTheCardShowsTheFileNameUntilThePageWasOpened() {
        XCTAssertEqual(PagePlayerRules.cardTitle(fileName: "a.html", openedTitle: nil), "a.html")
        XCTAssertEqual(PagePlayerRules.cardTitle(fileName: "a.html", openedTitle: "  "), "a.html")
        XCTAssertEqual(PagePlayerRules.cardTitle(fileName: "a.html", openedTitle: "Pulse toy"), "Pulse toy")
    }

    func testARefusalIsUnavailableAndATimeoutIsRetryable() {
        let refused = CoreError.Rejected(status: 404, code: "not_found", message: "gone", retryAfterMs: nil)
        let busy = CoreError.Rejected(status: 429, code: "rate_limited", message: "slow", retryAfterMs: 1000)

        XCTAssertEqual(PagePlayerRules.outcome(for: refused), .unavailable)

        guard case .stopped = PagePlayerRules.outcome(for: busy),
              case .stopped = PagePlayerRules.outcome(for: CoreError.Offline(reason: "x")),
              case .stopped = PagePlayerRules.outcome(for: CoreError.Unpaired) else {
            return XCTFail("these must offer a reload")
        }
    }

    func testTheSignalCountsShowsOfThePathAndRunEnds() {
        let file = FileCardFile(path: "a.html", name: "a.html", size: 5, kind: .file)
        let other = FileCardFile(path: "b.html", name: "b.html", size: 5, kind: .file)
        let rows = [
            ChatRow(key: "c1", revision: 1, body: .fileCard(files: [file], caption: nil)),
            ChatRow(key: "c2", revision: 1, body: .fileCard(files: [other], caption: nil)),
            ChatRow(key: "e", revision: 1, body: .runEnd(kind: .completed, label: "Done")),
        ]

        XCTAssertEqual(PagePlayerRules.signal(rows: rows, path: "a.html"), PageReloadSignal(shows: 1, runEnds: 1))
        XCTAssertEqual(PagePlayerRules.signal(rows: [], path: "a.html"), PageReloadSignal(shows: 0, runEnds: 0))
    }

    func testAPageReloadsWhenShownAgainOrTheTurnEnds() {
        let before = PageReloadSignal(shows: 1, runEnds: 1)

        XCTAssertTrue(PagePlayerRules.reloads(from: before, to: PageReloadSignal(shows: 2, runEnds: 1)))
        XCTAssertTrue(PagePlayerRules.reloads(from: before, to: PageReloadSignal(shows: 1, runEnds: 2)))
        XCTAssertFalse(PagePlayerRules.reloads(from: before, to: before))
    }

    @MainActor
    func testTheCardRemembersAnOpenedTitleAndARefusal() {
        PageCardMemory.reset()

        let key = PageCardMemory.key(chat: "c", path: "a.html")

        XCTAssertNil(PageCardMemory.title(for: key))
        PageCardMemory.markRefused(key)
        XCTAssertTrue(PageCardMemory.isRefused(key))
        PageCardMemory.remember(title: "Pulse toy", for: key)
        XCTAssertEqual(PageCardMemory.title(for: key), "Pulse toy")
        XCTAssertFalse(PageCardMemory.isRefused(key))
        PageCardMemory.reset()
    }

    @MainActor
    func testADialogCarriesTheFileNameNotMarkhor() {
        let alert = PageDialogs.alert(title: "pulse.html", message: "Hi", done: {})

        XCTAssertEqual(alert.title, "pulse.html")
        XCTAssertEqual(alert.message, "Hi")
        XCTAssertEqual(PageDialogs.openInSafari(host: "example.com", yes: {}).title, "Open example.com in Safari?")
    }
}
