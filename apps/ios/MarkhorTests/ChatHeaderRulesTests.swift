import XCTest
@testable import Markhor

final class ChatHeaderRulesTests: XCTestCase {
    func testMenuAlwaysHasFilesAndChanges() {
        XCTAssertEqual(ChatHeaderRules.menuItems(contextPercent: nil), [.files, .changes])
    }

    func testContextRowAppearsWithAPercentAndClampsAtHundred() {
        XCTAssertEqual(ChatHeaderRules.menuItems(contextPercent: 62), [.files, .changes, .context(percent: 62)])
        XCTAssertEqual(ChatHeaderRules.menuItems(contextPercent: 140).last, .context(percent: 100))
    }

    func testContextTitleReadsAsInfo() {
        XCTAssertEqual(ChatHeaderRules.contextTitle(percent: 62), "Context 62% used")
    }

    func testSubtitleJoinsProjectAndAgent() {
        XCTAssertEqual(ChatHeaderRules.subtitle(project: "markhor", agent: "Claude"), "markhor \u{00B7} Claude")
        XCTAssertEqual(ChatHeaderRules.subtitle(project: nil, agent: "Claude"), "Claude")
    }

    func testEmptySubtitleKeepsTheLineHeight() {
        XCTAssertEqual(ChatHeaderRules.subtitle(project: nil, agent: ""), " ")
    }
}
