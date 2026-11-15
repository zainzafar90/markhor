import XCTest
@testable import Markhor

final class ShelfPrefsTests: XCTestCase {
    private let keys = ["markhor.shelve.after", "markhor.shelve.keepOpenPrs", "markhor.shelve.kept"]

    override func setUp() {
        super.setUp()
        keys.forEach { UserDefaults.standard.removeObject(forKey: $0) }
        ShelfPrefs.onChange = nil
    }

    override func tearDown() {
        keys.forEach { UserDefaults.standard.removeObject(forKey: $0) }
        ShelfPrefs.onChange = nil
        super.tearDown()
    }

    func testTheDefaultIsThreeDaysWithOpenPrsKept() {
        let rule = ShelfPrefs.rule

        XCTAssertEqual(rule.afterDays, 3)
        XCTAssertTrue(rule.keepOpenPrs)
        XCTAssertTrue(rule.keptChats.isEmpty)
    }

    func testEveryChoiceMapsToItsDaysAndNeverMapsToNone() {
        XCTAssertEqual(ShelveAfter.allCases.map(\.days), [1, 3, 7, 14, nil])
        XCTAssertEqual(ShelveAfter.allCases.map(\.title), ["1 day", "3 days", "7 days", "14 days", "Never"])
    }

    func testChangesReachTheCoreAndSurviveARead() {
        var seen: [ShelfRule] = []

        ShelfPrefs.onChange = { seen.append($0) }
        ShelfPrefs.after = .never
        ShelfPrefs.keepOpenPrs = false
        ShelfPrefs.toggleKept("chat-a")

        XCTAssertEqual(seen.count, 3)
        XCTAssertNil(ShelfPrefs.rule.afterDays)
        XCTAssertFalse(ShelfPrefs.rule.keepOpenPrs)
        XCTAssertEqual(ShelfPrefs.rule.keptChats, ["chat-a"])

        ShelfPrefs.toggleKept("chat-a")
        XCTAssertTrue(ShelfPrefs.rule.keptChats.isEmpty)
    }

    func testAnUnknownSavedChoiceFallsBackToThreeDays() {
        UserDefaults.standard.set("5", forKey: "markhor.shelve.after")

        XCTAssertEqual(ShelfPrefs.after, .threeDays)
    }
}
