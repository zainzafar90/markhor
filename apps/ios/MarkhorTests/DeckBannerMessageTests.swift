import XCTest
@testable import Markhor

final class DeckBannerMessageTests: XCTestCase {
    private func snapshot(updating: Bool = false, offline: [String] = []) -> InboxSnapshot {
        InboxSnapshot(
            revision: 1, connection: .connected, updating: updating, serverNewer: false,
            cards: [], shelf: [], away: nil, offlineServers: offline
        )
    }

    func testNoMessageWhenConnectedAndIdle() {
        XCTAssertNil(DeckBanner.message(for: snapshot(), connection: .connected, notice: nil))
    }

    func testOfflineShowsWithEmptyDeck() {
        XCTAssertEqual(
            DeckBanner.message(for: snapshot(), connection: .offline, notice: nil), "Offline. Showing the last list."
        )
    }

    func testReconnectingShows() {
        XCTAssertEqual(
            DeckBanner.message(for: snapshot(), connection: .reconnecting, notice: nil),
            "Reconnecting. Showing the last list."
        )
    }

    func testUpdatingShows() {
        XCTAssertEqual(DeckBanner.message(for: snapshot(updating: true), connection: .connected, notice: nil), "Updating")
    }

    func testNoticeWinsOverConnection() {
        XCTAssertEqual(DeckBanner.message(for: snapshot(), connection: .offline, notice: "Hi"), "Hi")
    }

    func testOfflineServerWinsOverConnection() {
        XCTAssertEqual(
            DeckBanner.message(for: snapshot(offline: ["VPS"]), connection: .offline, notice: nil),
            "VPS is offline. Its chats may be out of date."
        )
    }
}
