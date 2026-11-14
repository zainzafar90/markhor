import XCTest
@testable import Markhor

final class ComposerLabelsTests: XCTestCase {
    func testTheLongSteerPromptIsShortened() {
        XCTAssertEqual(ComposerLabels.placeholder(reason: ComposerLabels.typePrompt), "Steer the agent")
    }

    func testOtherReasonsPassThrough() {
        XCTAssertEqual(ComposerLabels.placeholder(reason: "Offline: a steer is never queued."), "Offline: a steer is never queued.")
    }

    func testPillSplitsNameAndEffort() {
        XCTAssertEqual(ComposerLabels.pill(model: "Opus 5.5", effort: "high"), ComposerPillParts(name: "Opus 5.5", effort: "High"))
        XCTAssertEqual(ComposerLabels.pill(model: "Opus 5.5", effort: "high").title, "Opus 5.5 High")
    }

    func testPillDropsAPlaceholderEffort() {
        XCTAssertEqual(ComposerLabels.pill(model: "Opus", effort: "default"), ComposerPillParts(name: "Opus", effort: nil))
        XCTAssertEqual(ComposerLabels.modelTitle(model: "Opus", effort: " "), "Opus")
    }
}
