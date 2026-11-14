import XCTest
@testable import Markhor

final class ChatUserMetaTests: XCTestCase {
    private let zone = TimeZone(identifier: "UTC")!
    private let locale = Locale(identifier: "en_US")
    private let now = ISO8601DateFormatter().date(from: "2026-11-14T12:00:00Z")!

    private func parts(_ agent: AgentKind?, _ at: String?) -> ChatUserMeta.Parts {
        ChatUserMeta.parts(agent: agent, sentAt: at, now: now, zone: zone, locale: locale)
    }

    func testAgentAndTimeShowTogether() {
        let meta = parts(.claude, "2026-11-14T09:41:00Z")

        XCTAssertEqual(meta.sender, "Claude")
        XCTAssertTrue(meta.time?.contains("9:41") == true)
        XCTAssertTrue(meta.menuTitle?.hasPrefix("Sent to Claude, ") == true)
    }

    func testNeitherLeavesNothingToShow() {
        XCTAssertTrue(parts(nil, nil).isEmpty)
        XCTAssertNil(parts(nil, nil).menuTitle)
    }

    func testTimeAloneStillShows() {
        let meta = parts(nil, "2026-11-14T09:41:00Z")

        XCTAssertNil(meta.sender)
        XCTAssertEqual(meta.menuTitle, meta.time)
    }

    func testAnUnreadableTimeIsDropped() {
        XCTAssertNil(parts(.codex, "soon").time)
    }

    func testAnEarlierDayNamesItsDate() {
        XCTAssertTrue(parts(nil, "2026-11-10T09:41:00Z").time?.contains("Nov") == true)
        XCTAssertFalse(parts(nil, "2026-11-14T09:41:00Z").time?.contains("Nov") == true)
    }

    func testSpeechReadsYouTimeThenAgent() {
        let meta = parts(.claude, "2026-11-14T09:41:00Z")

        XCTAssertEqual(meta.speech, "You, \(meta.time ?? ""), sent to Claude")
        XCTAssertEqual(parts(nil, nil).speech, "You")
    }
}
