import XCTest
@testable import Markhor

final class DiffBranchRulesTests: XCTestCase {
    func testNoticesReadPerStep() {
        XCTAssertEqual(DiffBranchRules.notice(.done, step: .switchTo("dev")), "Switched to dev.")
        XCTAssertEqual(DiffBranchRules.notice(.done, step: .create("dev")), "Created dev.")
        XCTAssertEqual(DiffBranchRules.notice(.nothing, step: .switchTo("dev")), "Already on dev.")
    }

    func testBlankNameOrBusyCannotCreate() {
        XCTAssertFalse(DiffBranchRules.canCreate(" \n", busy: false))
        XCTAssertFalse(DiffBranchRules.canCreate("feat/x", busy: true))
        XCTAssertTrue(DiffBranchRules.canCreate("feat/x", busy: false))
    }

    func testFetchedBranchWinsOverTheDiffView() {
        XCTAssertEqual(DiffBranchRules.shown(fetched: "dev", view: "main"), "dev")
        XCTAssertEqual(DiffBranchRules.shown(fetched: nil, view: "main"), "main")
        XCTAssertNil(DiffBranchRules.shown(fetched: nil, view: nil))
    }

    func testSearchTextIsTrimmedAndBlankMeansNone() {
        XCTAssertNil(DiffBranchRules.query("  \n"))
        XCTAssertEqual(DiffBranchRules.query(" feat "), "feat")
    }
}
