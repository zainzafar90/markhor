import XCTest
@testable import Markhor

final class ChatToolGroupRulesTests: XCTestCase {
    private func line(_ status: ToolStatus, _ summary: String = "ls", name: String = "Bash") -> ToolLine {
        ToolLine(key: "k", name: name, summary: summary, status: status, hasOutput: true, images: StepImages(shown: [], more: 0), edits: [])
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

        XCTAssertEqual(summary.current, "Running cat a.ts")
        XCTAssertTrue(summary.working)
    }

    func testFailureStaysVisibleWhenCollapsed() {
        let summary = ChatToolGroupRules.summary(heading: "Ran 2 commands", items: [line(.failed), line(.done)])

        XCTAssertTrue(summary.failed)
    }

    func testAccessibleLabelNamesTheState() {
        let summary = ChatToolGroupRules.summary(heading: "Ran 2 commands", items: [line(.done), line(.done)])

        XCTAssertEqual(summary.accessibleLabel(open: false), "Ran 2 commands, collapsed")
        XCTAssertEqual(summary.accessibleLabel(open: true), "Ran 2 commands, expanded")
    }

    func testIconFollowsTheKindOfStep() {
        XCTAssertEqual(ChatStepIcon.of([line(.done), line(.done)]), .terminal)
        XCTAssertEqual(ChatStepIcon.of([line(.done, name: "Read")]), .read)
        XCTAssertEqual(ChatStepIcon.of([line(.done, name: "Write"), line(.done, name: "Edit")]), .edit)
        XCTAssertEqual(ChatStepIcon.of([line(.done), line(.done, name: "Read")]), .mixed)
        XCTAssertEqual(ChatStepIcon.of([line(.done, name: "Grep")]), .mixed)
    }

    func testASingleStepReadsAsWords() {
        let read = line(.done, "/tmp/shots/features.png", name: "Read")
        let summary = ChatToolGroupRules.summary(heading: "Read 1 file", items: [read])

        XCTAssertEqual(summary.heading, "Read features.png")
        XCTAssertNil(summary.current)
        XCTAssertEqual(ChatStepWords.words(line(.running, "cargo test")), "Running cargo test")
        XCTAssertEqual(ChatStepWords.words(line(.done, "", name: "Task")), "Used Task")
        XCTAssertEqual(ChatStepWords.words(line(.done, "", name: "Edit")), "Edited a file")
    }

    func testFailureIsNotReadTwiceWhenTheHeadingSaysIt() {
        let summary = ChatToolGroupRules.summary(heading: "Ran 2 commands, 1 failed", items: [line(.failed), line(.done)])

        XCTAssertEqual(summary.accessibleLabel(open: false), "Ran 2 commands, 1 failed, collapsed")
    }
}
