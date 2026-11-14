import XCTest
@testable import Markhor

final class ChatInlineChipTests: XCTestCase {
    private func span(_ text: String, code: Bool = false) -> InlineSpan {
        InlineSpan(text: text, bold: false, italic: false, strike: false, code: code, link: nil)
    }

    func testFillMixesTenPercentAccentIntoTheGround() {
        XCTAssertEqual(ChatInlineChip.fill(accent: 0xFFFFFF, ground: 0x000000), 0x1A1A1A)
        XCTAssertEqual(ChatInlineChip.fill(accent: 0x646464, ground: 0x646464), 0x646464)
    }

    func testChipTextReadsAtFourPointFiveToOneInBothSchemes() {
        for (name, palette) in [("night", R4.night), ("paper", R4.paper)] {
            let fill = ChatInlineChip.fill(accent: palette.accent, ground: palette.ground)

            let text = ChatInlineChip.textColour(palette)

            XCTAssertGreaterThanOrEqual(ChatInlineChip.contrast(text, fill), 4.5, name)
        }
    }

    func testContrastIsSymmetricAndBlackOnWhiteIs21() {
        XCTAssertEqual(ChatInlineChip.contrast(0x000000, 0xFFFFFF), 21, accuracy: 0.01)
        XCTAssertEqual(ChatInlineChip.contrast(0xFFFFFF, 0x000000), 21, accuracy: 0.01)
    }

    func testOnlyCodeRunsAreMarkedAsChips() {
        let text = ChatRichText.inline([span("run "), span("cargo test", code: true), span(" now")], style: .body)
        let whole = NSRange(location: 0, length: text.length)
        var marked: [NSRange] = []

        text.enumerateAttribute(ChatInlineChip.key, in: whole) { value, range, _ in
            if value as? Bool == true {
                marked.append(range)
            }
        }

        XCTAssertEqual(marked, [NSRange(location: 4, length: 10)])
    }

    func testPaddingRidesOnKernNotOnText() {
        let text = ChatRichText.inline([span("a "), span("b", code: true), span(" c")], style: .body)

        XCTAssertEqual(text.string, "a b c")
        XCTAssertEqual(text.attribute(.kern, at: 1, effectiveRange: nil) as? CGFloat, ChatInlineChip.sidePad)
        XCTAssertEqual(text.attribute(.kern, at: 2, effectiveRange: nil) as? CGFloat, ChatInlineChip.sidePad)
        XCTAssertNil(text.attribute(.kern, at: 0, effectiveRange: nil))
    }

    func testTablesGetNoChipMarker() {
        let text = ChatRichText.inline([span("x", code: true)], style: .body, chips: false)

        XCTAssertNil(text.attribute(ChatInlineChip.key, at: 0, effectiveRange: nil))
    }

    func testChipsKeepTheParagraphLineHeight() {
        let text = ChatRichText.inline([span("x", code: true)], style: .body)
        let paragraph = text.attribute(.paragraphStyle, at: 0, effectiveRange: nil) as? NSParagraphStyle

        XCTAssertEqual(paragraph?.minimumLineHeight, ChatRichStyle.body.lineHeight * ChatTextSize.current.factor)
        XCTAssertEqual(paragraph?.maximumLineHeight, paragraph?.minimumLineHeight)
    }
}
