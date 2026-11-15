import XCTest
@testable import Markhor

final class ChatToolDisplayTests: XCTestCase {
    private func line(_ status: ToolStatus) -> ToolLine {
        ToolLine(key: "k", name: "Bash", summary: "ls", status: status, hasOutput: true, images: StepImages(shown: [], more: 0), edits: [])
    }

    func testShowAllKeepsEveryGroup() {
        XCTAssertFalse(ChatToolDisplay.showAll.hides([line(.done)]))
    }

    func testHideSuccessfulKeepsRunningAndFailedGroups() {
        XCTAssertTrue(ChatToolDisplay.hideSuccessful.hides([line(.done), line(.done)]))
        XCTAssertFalse(ChatToolDisplay.hideSuccessful.hides([line(.done), line(.running)]))
        XCTAssertFalse(ChatToolDisplay.hideSuccessful.hides([line(.failed)]))
    }

    func testHideAllStillShowsFailures() {
        XCTAssertTrue(ChatToolDisplay.hideAll.hides([line(.running)]))
        XCTAssertFalse(ChatToolDisplay.hideAll.hides([line(.done), line(.failed)]))
    }

    func testCodeFontFallsBackToTheSystemMono() {
        XCTAssertEqual(ChatCodeFont.system.font(13).pointSize, ChatCodeFont.classic.font(13).pointSize, accuracy: 0.5)
    }
}
