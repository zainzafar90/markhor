import XCTest
@testable import Markhor

final class SpeechTextTests: XCTestCase {
    private func span(_ text: String, link: String? = nil) -> InlineSpan {
        InlineSpan(text: text, bold: false, italic: false, strike: false, code: false, link: link)
    }

    func testCodeBlocksAreDropped() {
        let body = RowBody.assistant(
            blocks: [.paragraph(spans: [span("Run this.")]), .code(language: "sh", text: "rm -rf /")], streaming: false
        )

        XCTAssertEqual(SpeechText.of(body), "Run this.")
    }

    func testLinkAddressesBecomeALink() {
        XCTAssertEqual(SpeechText.clean("see https://example.com/a now"), "see a link now")
        XCTAssertEqual(SpeechText.clean("(https://x.io)"), "a link")
    }

    func testMarksAreStrippedButUnderscoresStay() {
        XCTAssertEqual(SpeechText.clean("**bold** snake_case `x`"), "bold snake_case x")
    }

    func testOnlyAssistantRowsSpeak() {
        XCTAssertNil(SpeechText.of(.reasoning(summary: "hmm", text: "hmm")))
    }

    func testCodeOnlyReplyHasNothingToSpeak() {
        XCTAssertNil(SpeechText.of(.assistant(blocks: [.code(language: nil, text: "x")], streaming: false)))
    }
}
