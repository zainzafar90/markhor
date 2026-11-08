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

    func testRestartDropsNoticesOfPairingsThatAreGone() {
        let kept = AttentionNotices.identifier(alert(failed: false, pairingId: "p1"))
        let gone = AttentionNotices.identifier(alert(failed: true, pairingId: "p2"))
        let other = "unrelated-notice"

        XCTAssertEqual(AttentionNotices.stale([kept, gone, other], keeping: ["p1"]), [gone])
        XCTAssertEqual(AttentionNotices.stale([kept, gone], keeping: []), [kept, gone])
    }
}
