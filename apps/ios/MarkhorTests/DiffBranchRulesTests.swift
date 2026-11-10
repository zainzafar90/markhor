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
}
