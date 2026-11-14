import XCTest
@testable import Markhor

final class ChatReplyRulesTests: XCTestCase {
    private let reply = RowBody.assistant(blocks: [.rule], streaming: false)
    private let streaming = RowBody.assistant(blocks: [.rule], streaming: true)
    private let note = RowBody.notice(text: "n")
    private let end = RowBody.runEnd(kind: .completed, label: "Finished")
    private let prompt = RowBody.user(text: "hi", attachments: [], state: .sent, commandId: nil, sentAt: nil, recovery: [], agent: nil)

    func testStreamingReplyHasNoActions() {
        XCTAssertFalse(ChatReplyRules.showsActions(streaming, later: [], running: false))
    }

    func testLastReplyOfFinishedTurnShows() {
        XCTAssertTrue(ChatReplyRules.showsActions(reply, later: [end], running: false))
        XCTAssertTrue(ChatReplyRules.showsActions(reply, later: [], running: false))
    }

    func testEarlierReplyInTheSameTurnHasNone() {
        XCTAssertFalse(ChatReplyRules.showsActions(reply, later: [note, reply, end], running: false))
    }

    func testRunningTurnWaitsForTheEnd() {
        XCTAssertFalse(ChatReplyRules.showsActions(reply, later: [note], running: true))
        XCTAssertTrue(ChatReplyRules.showsActions(reply, later: [note, end], running: true))
    }

    func testNextPromptEndsTheTurn() {
        XCTAssertTrue(ChatReplyRules.showsActions(reply, later: [prompt, reply], running: true))
    }

    func testEmptyReplyHasNoActions() {
        XCTAssertFalse(ChatReplyRules.showsActions(.assistant(blocks: [], streaming: false), later: [], running: false))
    }

    func testNonReplyRowsHaveNone() {
        XCTAssertFalse(ChatReplyRules.showsActions(note, later: [], running: false))
    }
}
