import XCTest
@testable import Markhor

@MainActor
final class ChatListViewTests: XCTestCase {
    private func spans(_ text: String) -> [InlineSpan] {
        [InlineSpan(text: text, bold: false, italic: false, strike: false, code: false, link: nil)]
    }

    private func rows(_ list: ChatListView) -> [ChatListRow] {
        list.arrangedSubviews.compactMap { $0 as? ChatListRow }
    }

    func testAnItemKeepsItsHeadingFirstAndItsCodeBlock() {
        let list = ChatListView()
        let item = ListItem(checked: nil, blocks: [.heading(level: 1, spans: spans("Important")), .code(language: nil, text: "make run")])

        list.show(ordered: false, start: nil, items: [item])

        let content = rows(list)[0].content.arrangedSubviews

        XCTAssertEqual(content.count, 2)
        XCTAssertTrue(content[0] is ChatTextBlockView)
        XCTAssertTrue(content[1] is ChatCodeBlockView)
    }

    func testAnItemKeepsItsQuoteAndTable() {
        let list = ChatListView()
        let cell = TableCell(spans: spans("a"))
        let item = ListItem(checked: nil, blocks: [
            .paragraph(spans: spans("Run")),
            .quote(blocks: [.paragraph(spans: spans("note"))]),
            .table(aligns: [.start], header: [cell], rows: [[cell]]),
        ])

        list.show(ordered: true, start: 3, items: [item])

        let content = rows(list)[0].content.arrangedSubviews

        XCTAssertTrue(content[1] is ChatQuoteView)
        XCTAssertTrue(content[2] is ChatTableBlockView)
        XCTAssertEqual(ChatListView.marker(true, 3, 0, item), "3.")
    }

    func testTheSameItemsWithNewNumberingRedrawTheMarkers() {
        let list = ChatListView()
        let item = ListItem(checked: nil, blocks: [.paragraph(spans: spans("step"))])

        list.show(ordered: false, start: nil, items: [item])
        list.show(ordered: true, start: 5, items: [item])

        XCTAssertEqual(rows(list)[0].marker.text, "5.")
    }
}
