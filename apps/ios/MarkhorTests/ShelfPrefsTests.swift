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
    }

    func testEveryChoiceMapsToItsDaysAndNeverMapsToNone() {
        XCTAssertEqual(ShelveAfter.allCases.map(\.days), [1, 3, 7, 14, nil])
        XCTAssertEqual(ShelveAfter.allCases.map(\.title), ["1 day", "3 days", "7 days", "14 days", "Never"])
        XCTAssertEqual(ShelveAfter.allCases.map { ShelveAfter(days: $0.days) }, ShelveAfter.allCases)
        XCTAssertNil(ShelveAfter(days: 5))
    }

    func testAppliedRulesReachTheCoreOnceEachAndARepeatChangesNothing() {
        var seen: [ShelfRule] = []
        let never = ShelfRule(afterDays: nil, keepOpenPrs: false)

        ShelfPrefs.onChange = { seen.append($0) }
        ShelfPrefs.apply(never)
        ShelfPrefs.apply(never)

        XCTAssertEqual(seen, [never])
        XCTAssertEqual(ShelfPrefs.rule, never)
    }

    func testAChoiceThePhoneDoesNotOfferIsIgnored() {
        ShelfPrefs.apply(ShelfRule(afterDays: 5, keepOpenPrs: false))

        XCTAssertEqual(ShelfPrefs.rule, ShelfRule(afterDays: 3, keepOpenPrs: true))
    }

    func testAnUnknownSavedChoiceFallsBackToThreeDays() {
        UserDefaults.standard.set("5", forKey: "markhor.shelve.after")

        XCTAssertEqual(ShelfPrefs.after, .threeDays)
    }

    func testOldKeepMarksAreForgottenOnlyOnceTheServerHasThem() {
        UserDefaults.standard.set(["a", "b"], forKey: "markhor.shelve.kept")

        ShelfPrefs.forget(legacyKept: ["a"])
        XCTAssertEqual(ShelfPrefs.legacyKept, ["b"])

        ShelfPrefs.forget(legacyKept: ["b", "c"])
        XCTAssertTrue(ShelfPrefs.legacyKept.isEmpty)
    }

    func testTheServerSettingMigratesByTheSharedRule() {
        let unset = ShelfServerSetting(configured: false, rule: ShelfRule(afterDays: 3, keepOpenPrs: true))
        let set = ShelfServerSetting(configured: true, rule: ShelfRule(afterDays: 7, keepOpenPrs: true))
        let changed = ShelfRule(afterDays: 14, keepOpenPrs: true)

        XCTAssertEqual(shelfMigration(server: unset, local: changed), .pushLocal)
        XCTAssertEqual(shelfMigration(server: unset, local: ShelfRule(afterDays: 3, keepOpenPrs: true)), .nothing)
        XCTAssertEqual(shelfMigration(server: set, local: changed), .adoptServer)
        XCTAssertEqual(shelfMigration(server: set, local: set.rule), .nothing)
    }
}
