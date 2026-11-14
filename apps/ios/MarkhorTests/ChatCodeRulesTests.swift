import XCTest
@testable import Markhor

final class ChatCodeRulesTests: XCTestCase {
    func testLanguageShowsInLowerCase() {
        XCTAssertEqual(ChatCodeRules.languageLabel("Bash"), "bash")
        XCTAssertEqual(ChatCodeRules.languageLabel("TypeScript"), "typescript")
    }

    func testOnlyTheFirstWordOfTheFenceCounts() {
        XCTAssertEqual(ChatCodeRules.languageLabel("rust ignore"), "rust")
    }

    func testNoLanguageShowsNothing() {
        XCTAssertNil(ChatCodeRules.languageLabel(nil))
        XCTAssertNil(ChatCodeRules.languageLabel(""))
        XCTAssertNil(ChatCodeRules.languageLabel("   "))
    }

    func testOnlyTheClosingNewlineIsDropped() {
        XCTAssertEqual(ChatCodeRules.trimmed("a\nb\n"), "a\nb")
        XCTAssertEqual(ChatCodeRules.trimmed("a\n\n"), "a\n")
        XCTAssertEqual(ChatCodeRules.trimmed("a"), "a")
    }
}
