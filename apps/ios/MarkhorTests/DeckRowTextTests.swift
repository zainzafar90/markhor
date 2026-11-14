import XCTest
@testable import Markhor

final class DeckRowTextTests: XCTestCase {
    private let now: Int64 = 10_000_000

    private func card(
        status: CardStatus = .done, server: String = "s1", title: String = "Fix sync", project: String? = "markhor",
        ask: CardAsk? = nil, failReason: String? = nil, note: String? = nil, tasks: UInt32 = 0
    ) -> InboxCard {
        InboxCard(
            id: "c1", serverId: server, serverName: "MacBook", title: title, projectId: nil, projectName: project, agent: .claude,
            status: status, stepsDone: 0, stepsTotal: 0, activeAtMs: now - 120_000, waitingSinceMs: nil, ask: ask,
            failReason: failReason, unsentNote: note, changes: nil, unread: false, pinned: false, backgroundTasks: tasks
        )
    }

    func testQuietRowShowsProjectAndAge() {
        XCTAssertEqual(DeckRowText.line(for: card(), shelved: false, nowMs: now), DeckRowLine(lead: nil, rest: "markhor \u{00B7} 2m", tone: .quiet))
    }

    func testAskLeadsWithItsLabelInAttention() {
        let ask = CardAsk(kind: .approval, label: "Waiting for you", approvalId: "a", questionId: nil)
        let line = DeckRowText.line(for: card(status: .needsYou, ask: ask), shelved: false, nowMs: now)

        XCTAssertEqual(line.lead, "Waiting for you")
        XCTAssertEqual(line.tone, .attention)
    }

    func testNeedsYouWithoutAnAskStillSaysSo() {
        XCTAssertEqual(DeckRowText.line(for: card(status: .needsYou), shelved: false, nowMs: now).lead, "Needs you")
    }

    func testFailureShowsItsReasonOrAWord() {
        XCTAssertEqual(DeckRowText.line(for: card(status: .failed, failReason: "Tests failed"), shelved: false, nowMs: now).lead, "Tests failed")
        XCTAssertEqual(DeckRowText.line(for: card(status: .failed), shelved: false, nowMs: now).lead, "Failed")
    }

    func testShelvedWithoutTasksIsLabelled() {
        XCTAssertEqual(DeckRowText.line(for: card(), shelved: true, nowMs: now).lead, "Shelved")
        XCTAssertNil(DeckRowText.line(for: card(tasks: 2), shelved: true, nowMs: now).lead)
    }

    func testRowWithoutAProjectKeepsTheAge() {
        XCTAssertEqual(DeckRowText.line(for: card(project: nil), shelved: false, nowMs: now).rest, "2m")
    }

    func testFilterByMachineKeepsOrder() {
        let cards = [card(server: "a", title: "one"), card(server: "b", title: "two"), card(server: "a", title: "three")]

        XCTAssertEqual(DeckFilter.visible(cards, serverId: "a", query: "").map(\.title), ["one", "three"])
        XCTAssertEqual(DeckFilter.visible(cards, serverId: nil, query: "").count, 3)
    }

    func testFilterByTextMatchesTitleProjectAndMachine() {
        let cards = [card(title: "Dark mode", project: "site"), card(title: "Sync", project: "core")]

        XCTAssertEqual(DeckFilter.visible(cards, serverId: nil, query: " DARK ").map(\.title), ["Dark mode"])
        XCTAssertEqual(DeckFilter.visible(cards, serverId: nil, query: "core").map(\.title), ["Sync"])
        XCTAssertEqual(DeckFilter.visible(cards, serverId: nil, query: "macbook").count, 2)
        XCTAssertTrue(DeckFilter.visible(cards, serverId: nil, query: "zzz").isEmpty)
    }
}
