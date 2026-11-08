import XCTest
@testable import Markhor

final class AttentionNoticesTests: XCTestCase {
    private func alert(failed: Bool, pairingId: String = "p1") -> AttentionAlert {
        AttentionAlert(id: "c1", failed: failed, key: "k", pairingId: pairingId)
    }

    func testNoticeWordsAreFixed() {
        let asked = AttentionNotices.content(for: alert(failed: false))
        let failed = AttentionNotices.content(for: alert(failed: true))

        XCTAssertEqual(asked.body, "A chat needs you")
        XCTAssertEqual(failed.body, "A chat failed")
    }

    func testNoticeBelongsOnlyToItsServer() {
        let notice = AttentionNotices.identifier(alert(failed: false))

        XCTAssertTrue(AttentionNotices.belongs(notice, to: ["p1"]))
        XCTAssertFalse(AttentionNotices.belongs(notice, to: ["p2"]))
        XCTAssertFalse(AttentionNotices.belongs(notice, to: []))
    }
}
