import Foundation
import os

/* run with -selftest */
enum AttentionSelfTest {
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "selftest")

    static func run() {
        let failures = checks().filter { !$0.passed }.map(\.name)

        if failures.isEmpty {
            log.notice("attention selftest pass")
        } else {
            log.error("attention selftest FAIL \(failures.joined(separator: ","), privacy: .public)")
        }
    }

    private static func checks() -> [(name: String, passed: Bool)] {
        [
            ("fixed-words", fixedWords()), ("link-fence", linkFence()),
            ("shelf-counts", shelfCounts()), ("reschedule", reschedule()),
            ("per-server", perServer()),
        ]
    }

    private static func alert(failed: Bool) -> AttentionAlert {
        AttentionAlert(id: "c1", failed: failed, key: "k", pairingId: "p1")
    }

    private static func perServer() -> Bool {
        let notice = AttentionNotices.identifier(alert(failed: false))

        return AttentionNotices.belongs(notice, to: ["p1"])
            && !AttentionNotices.belongs(notice, to: ["p2"])
            && !AttentionNotices.belongs(notice, to: [])
    }

    private static func fixedWords() -> Bool {
        let asked = AttentionNotices.content(for: alert(failed: false))
        let failed = AttentionNotices.content(for: alert(failed: true))

        return asked.title == "Markhor" && failed.title == "Markhor"
            && asked.body == "A chat needs you" && failed.body == "A chat failed"
            && asked.userInfo.count == 1
    }

    private static func linkFence() -> Bool {
        let link = AttentionNotice.link(chatId: "c1", pairingId: "p1")

        guard let url = URL(string: link), let other = URL(string: "markhor://chat/c1") else {
            return false
        }

        let known: (String) -> String? = { $0 == "p1" ? "vps" : nil }

        return AttentionNotice.chatTarget(in: url, serverFor: known, fallback: "primary")?.serverId == "vps"
            && AttentionNotice.chatTarget(in: url, serverFor: known, fallback: "primary")?.chatId == "c1"
            && AttentionNotice.chatTarget(in: url, serverFor: { _ in nil }, fallback: "primary") == nil
            && AttentionNotice.chatTarget(in: other, serverFor: known, fallback: "primary")?.serverId == "primary"
            && AttentionNotice.chatTarget(in: other, serverFor: known, fallback: nil) == nil
    }

    private static func card(_ status: CardStatus) -> InboxCard {
        InboxCard(
            id: "c1", serverId: "primary", serverName: nil, title: "t", projectId: nil, projectName: nil, agent: .claude, status: status,
            stepsDone: 0, stepsTotal: 0, activeAtMs: 0, waitingSinceMs: nil, ask: nil, failReason: nil,
            unsentNote: nil, changes: nil, unread: false, pinned: false, backgroundTasks: 0
        )
    }

    private static func shelfCounts() -> Bool {
        let shelved = InboxSnapshot(
            revision: 1, connection: .connected, updating: false, serverNewer: false,
            cards: [card(.idle)], shelf: [card(.working)], away: nil, offlineServers: []
        )
        let quiet = InboxSnapshot(
            revision: 1, connection: .connected, updating: false, serverNewer: false,
            cards: [card(.idle)], shelf: [card(.done)], away: nil, offlineServers: []
        )

        return AttentionNotice.isRunning(shelved) && !AttentionNotice.isRunning(quiet)
    }

    private static func reschedule() -> Bool {
        BackgroundRefresh.shouldReschedule(after: .done) && BackgroundRefresh.shouldReschedule(after: .failed)
            && !BackgroundRefresh.shouldReschedule(after: .unpaired)
            && !BackgroundRefresh.shouldReschedule(after: .done, foreground: true)
            && ActivityWindow.counts(.presses) && ActivityWindow.counts(.touches)
            && !ActivityWindow.counts(.motion)
    }
}
