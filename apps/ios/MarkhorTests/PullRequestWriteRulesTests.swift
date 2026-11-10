import XCTest
@testable import Markhor

final class PullRequestWriteRulesTests: XCTestCase {
    func testCommentIsTrimmed() {
        XCTAssertEqual(PullRequestWriteRules.checkComment("  hi \n"), .ready("hi"))
    }

    func testBlankCommentIsEmpty() {
        XCTAssertEqual(PullRequestWriteRules.checkComment(" \n\t"), .empty)
        XCTAssertNotNil(PullRequestWriteRules.problem(.empty))
    }

    func testCapIsInclusive() {
        let cap = PullRequestWriteRules.commentCap

        XCTAssertEqual(PullRequestWriteRules.checkComment(String(repeating: "a", count: cap)), .ready(String(repeating: "a", count: cap)))
        XCTAssertEqual(PullRequestWriteRules.checkComment(String(repeating: "a", count: cap + 1)), .tooLong)
    }

    func testOnlyOpenAndDraftTakeWrites() {
        XCTAssertTrue(PullRequestWriteRules.canWrite(.open))
        XCTAssertTrue(PullRequestWriteRules.canWrite(.draft))
        XCTAssertFalse(PullRequestWriteRules.canWrite(.merged))
        XCTAssertFalse(PullRequestWriteRules.canWrite(.closed))
    }
}
