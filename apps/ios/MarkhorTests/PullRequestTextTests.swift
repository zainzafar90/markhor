import XCTest
@testable import Markhor

final class PullRequestTextTests: XCTestCase {
    private func row(author: String = "sam", state: PullRequestState = .open) -> PullRequestRow {
        PullRequestRow(number: 12, url: "https://github.com/a/b/pull/12", title: "Fix", author: author, state: state, checks: nil, stack: nil)
    }

    func testStatesReadInPlainWords() {
        XCTAssertEqual(PullRequestText.state(.draft), "Draft")
        XCTAssertEqual(PullRequestText.state(.merged), "Merged")
    }

    func testStackNamesTheOrder() {
        XCTAssertEqual(PullRequestText.stack(PullRequestStackPlace(position: 2, total: 3)), "Stack 2 of 3")
        XCTAssertNil(PullRequestText.stack(nil))
    }

    func testFactsLeaveOutWhatIsUnknown() {
        let detail = PullRequestDetail(number: 12, url: "", title: "Fix", author: "sam", state: .open, headBranch: "fix", baseBranch: "main", headSha: "abc123", checks: nil, review: .approved, reviewers: [])
        let labels = PullRequestText.facts(detail).map { $0.0 }

        XCTAssertEqual(labels, ["State", "Author", "Branches", "Review"])
    }

    func testNoChecksShowNothing() {
        XCTAssertNil(PullRequestText.checks(nil))
        XCTAssertEqual(PullRequestText.checks(.failing), "Checks failing")
    }

    func testBylineNamesTheAuthorWhenKnown() {
        XCTAssertEqual(PullRequestText.byline(row()), "#12 by sam")
        XCTAssertEqual(PullRequestText.byline(row(author: "")), "#12")
    }

    func testOnlyWebLinksOpen() {
        XCTAssertNotNil(PullRequestText.link("https://github.com/a/b/pull/12"))
        XCTAssertNil(PullRequestText.link("javascript:alert(1)"))
        XCTAssertNil(PullRequestText.link("tel:123"))
    }
}
