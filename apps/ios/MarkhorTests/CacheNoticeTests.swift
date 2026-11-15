import XCTest
@testable import Markhor

/* the core decides; this proves the words and the buttons line up */
final class CacheNoticeTests: XCTestCase {
    private let last = "2026-11-15T01:00:00Z"
    private let twoHours: Int64 = 2 * 3_600_000

    private func notice(tokens: UInt64, mode: IdleMode?) -> CacheNoticeView? {
        let start = Int64(ISO8601DateFormatter().date(from: last)?.timeIntervalSince1970 ?? 0) * 1000

        return cacheNotice(
            agent: .claude, lastModelAt: last, contextTokens: tokens, nowMs: start + twoHours,
            dismissedFor: nil, mode: mode
        )
    }

    func testAnIdleBigChatWithTheModeOnSaysItWillCompact() {
        let shown = notice(tokens: 250_000, mode: .onReturn)

        XCTAssertEqual(shown?.text, "Idle 2 h \u{b7} will compact about 250K tokens before sending")
        XCTAssertEqual(shown?.compactsFirst, true)
    }

    func testTheOldNoticeStaysBetweenTheFloorsAndWhenTheModeIsOffOrUnknown() {
        for shown in [notice(tokens: 120_000, mode: .onReturn), notice(tokens: 250_000, mode: .never), notice(tokens: 250_000, mode: nil)] {
            XCTAssertEqual(shown?.compactsFirst, false)
            XCTAssertTrue(shown?.text.hasPrefix("This chat has been idle for 2 h.") == true)
        }
    }

    func testTheWillCompactLineOffersOnlySendWithoutCompacting() {
        let bar = ComposerCacheNotice()
        var skipped = 0
        var compacted = 0

        bar.sendAsIs = { skipped += 1 }
        bar.compact = { compacted += 1 }
        bar.show(notice(tokens: 250_000, mode: .onReturn))

        XCTAssertFalse(bar.isHidden)
        XCTAssertEqual(buttonTitles(in: bar), ["Send without compacting"])
        press(bar, "Send without compacting")
        XCTAssertEqual([skipped, compacted], [1, 0])
    }

    func testTheOldLineOffersCompactFirstAndDismiss() {
        let bar = ComposerCacheNotice()
        var compacted = 0

        bar.compact = { compacted += 1 }
        bar.show(notice(tokens: 120_000, mode: .onReturn))

        XCTAssertEqual(buttonTitles(in: bar), ["Compact first", "Dismiss"])
        press(bar, "Compact first")
        XCTAssertEqual(compacted, 1)

        bar.show(nil)
        XCTAssertTrue(bar.isHidden)
    }

    private func buttons(in view: UIView) -> [UIButton] {
        view.subviews.flatMap { sub in (sub as? UIButton).map { [$0] } ?? buttons(in: sub) }
    }

    private func buttonTitles(in view: UIView) -> [String] {
        buttons(in: view).filter { !$0.isHidden }.compactMap { $0.title(for: .normal) }
    }

    private func press(_ view: UIView, _ title: String) {
        buttons(in: view).first { $0.title(for: .normal) == title }?.sendActions(for: .touchUpInside)
    }
}
