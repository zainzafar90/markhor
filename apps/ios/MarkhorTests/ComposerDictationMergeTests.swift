import XCTest
@testable import Markhor

final class ComposerDictationMergeTests: XCTestCase {
    func testInsertsAtTheCaretWithSpaces() {
        let merged = DictationMerge.apply(prefix: "fix the", suffix: "bug", transcript: "login")

        XCTAssertEqual(merged.text, "fix the login bug")
        XCTAssertEqual(merged.caret, "fix the login".utf16.count)
    }

    func testEmptyDraftTakesTheTranscriptAlone() {
        XCTAssertEqual(DictationMerge.apply(prefix: "", suffix: "", transcript: " hello ").text, "hello")
    }

    func testNoExtraSpaceNextToWhitespaceOrNewline() {
        let merged = DictationMerge.apply(prefix: "a\n", suffix: " b", transcript: "x")

        XCTAssertEqual(merged.text, "a\nx b")
    }

    func testEmptyTranscriptRestoresTheDraft() {
        let merged = DictationMerge.apply(prefix: "a", suffix: "b", transcript: "  ")

        XCTAssertEqual(merged.text, "ab")
        XCTAssertEqual(merged.caret, 1)
    }

    func testCaretCountsUtf16ForEmoji() {
        XCTAssertEqual(DictationMerge.apply(prefix: "😀", suffix: "", transcript: "hi").caret, 5)
    }
}
