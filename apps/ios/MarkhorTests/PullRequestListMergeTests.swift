import XCTest
@testable import Markhor

final class PullRequestListMergeTests: XCTestCase {
    private func row(_ number: UInt64, _ title: String = "t") -> PullRequestRow {
        PullRequestRow(number: number, url: "", title: title, author: "sam", state: .open, checks: nil, stack: nil)
    }

    func testOverlapKeepsOneRowAndTheNewerOne() {
        let merged = PullRequestListMerge.rows([row(3), row(2, "old")], [row(2, "new"), row(1)])

        XCTAssertEqual(merged.map(\.number), [3, 2, 1])
        XCTAssertEqual(merged[1].title, "new")
    }

    func testDisjointPagesJoinInOrder() {
        XCTAssertEqual(PullRequestListMerge.rows([row(3)], [row(2)]).map(\.number), [3, 2])
    }
}
