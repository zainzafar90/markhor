import XCTest
@testable import Markhor

final class ChatBackgroundRulesTests: XCTestCase {
    func testOneTaskReadsSingular() {
        XCTAssertEqual(ChatBackgroundRules.lineText(count: 1), "1 running task")
    }

    func testManyTasksReadPlural() {
        XCTAssertEqual(ChatBackgroundRules.lineText(count: 2), "2 running tasks")
        XCTAssertEqual(ChatBackgroundRules.lineText(count: 23), "23 running tasks")
    }

    func testNothingIsSaidWhenEveryTaskIsListed() {
        XCTAssertNil(ChatBackgroundRules.unlistedText(total: 20, listed: 20))
        XCTAssertNil(ChatBackgroundRules.unlistedText(total: 3, listed: 3))
    }

    func testTheUnlistedRemainderIsCounted() {
        XCTAssertEqual(ChatBackgroundRules.unlistedText(total: 25, listed: 20), "5 more tasks are not listed")
        XCTAssertEqual(ChatBackgroundRules.unlistedText(total: 21, listed: 20), "1 more task is not listed")
    }

    func testKindsKeepTheirWordsAndSymbols() {
        XCTAssertEqual(ChatBackgroundRules.kindWord(.command), "Command")
        XCTAssertEqual(ChatBackgroundRules.kindWord(.agent), "Agent")
        XCTAssertEqual(ChatBackgroundRules.symbol(.command), "terminal")
        XCTAssertEqual(ChatBackgroundRules.symbol(.agent), "diamond")
    }

    func testRestingChatsWithTasksReadAsWorking() {
        XCTAssertEqual(ChatBackgroundRules.markStatus(.idle, tasks: 1), .working)
        XCTAssertEqual(ChatBackgroundRules.markStatus(.done, tasks: 2), .working)
    }

    func testOtherStatusesAndNoTasksKeepTheirMark() {
        XCTAssertEqual(ChatBackgroundRules.markStatus(.idle, tasks: 0), .idle)
        XCTAssertEqual(ChatBackgroundRules.markStatus(.needsYou, tasks: 3), .needsYou)
        XCTAssertEqual(ChatBackgroundRules.markStatus(.failed, tasks: 3), .failed)
    }
}
