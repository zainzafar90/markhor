import XCTest
@testable import Markhor

final class ComposerLabelsTests: XCTestCase {
    func testTheLongSteerPromptIsShortened() {
        XCTAssertEqual(ComposerLabels.placeholder(reason: ComposerLabels.typePrompt), "Steer the agent")
    }

    func testOtherReasonsPassThrough() {
        XCTAssertEqual(ComposerLabels.placeholder(reason: "Offline: a steer is never queued."), "Offline: a steer is never queued.")
    }
}
