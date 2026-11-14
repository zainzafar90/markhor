import XCTest
@testable import Markhor

final class ChatToolGroupRulesTests: XCTestCase {
    private func line(_ status: ToolStatus, _ summary: String = "ls") -> ToolLine {
        ToolLine(key: "k", name: "Bash", summary: summary, status: status, hasOutput: true)
    }

    func testGroupsStartCollapsed() {
        XCTAssertFalse(ChatToolGroupRules.isOpen("a", in: []))
        XCTAssertTrue(ChatToolGroupRules.isOpen("a", in: ["a"]))
        XCTAssertFalse(ChatToolGroupRules.isOpen("b", in: ["a"]))
    }

    func testFinishedGroupShowsOnlyTheHeading() {
        let summary = ChatToolGroupRules.summary(heading: "Ran 2 commands", items: [line(.done), line(.done)])

        XCTAssertNil(summary.current)
        XCTAssertFalse(summary.failed)
    }

    func testRunningGroupShowsTheCurrentCommand() {
        let summary = ChatToolGroupRules.summary(heading: "Running", items: [line(.done), line(.running, "cat a.ts")])

        XCTAssertEqual(summary.current, "Bash cat a.ts")
    }

    func testFailureStaysVisibleWhenCollapsed() {
        let summary = ChatToolGroupRules.summary(heading: "Ran 2 commands", items: [line(.failed), line(.done)])

        XCTAssertTrue(summary.failed)
    }

    func testAccessibleLabelNamesTheState() {
        let summary = ChatToolGroupRules.summary(heading: "Ran 2 commands", items: [line(.done)])

        XCTAssertEqual(summary.accessibleLabel(open: false), "Ran 2 commands, collapsed")
        XCTAssertEqual(summary.accessibleLabel(open: true), "Ran 2 commands, expanded")
    }
}
