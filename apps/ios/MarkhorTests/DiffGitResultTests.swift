import XCTest
@testable import Markhor

final class DiffGitResultTests: XCTestCase {
    func testNeedsConfirmBecomesAQuestionForBothSteps() {
        let outcome = GitOutcome.needsConfirm(question: "main is the default branch.")

        XCTAssertEqual(DiffGitResult.of(outcome, step: .push), .ask("main is the default branch."))
        XCTAssertEqual(DiffGitResult.of(outcome, step: .commit("x")), .ask("main is the default branch."))
    }

    func testDoneAndNothingReadPerStep() {
        XCTAssertEqual(DiffGitResult.of(.done, step: .commit("x")), .notice("Committed."))
        XCTAssertEqual(DiffGitResult.of(.nothing, step: .push), .notice("Nothing to push."))
    }
}
