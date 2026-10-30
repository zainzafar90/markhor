import Foundation
import os

/* run with -selftest; logs one pass or fail line */
enum AttentionSelfTest {
    private static let log = Logger(subsystem: "local.zenro.mobile", category: "selftest")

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
        ]
    }

    private static func alert(failed: Bool) -> AttentionAlert {
        AttentionAlert(id: "c1", failed: failed, key: "k", pairingId: "p1")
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

        guard let url = URL(string: link), let other = URL(string: "markhor://chat/c1"),
              let old = URL(string: "zenro://chat/c1?p=p1"), let oldPlain = URL(string: "zenro://chat/c1")
        else {
            return false
        }

        return AttentionNotice.chatId(in: url, current: "p1") == "c1"
            && AttentionNotice.chatId(in: old, current: "p1") == "c1"
            && AttentionNotice.chatId(in: url, current: "p2") == nil
            && AttentionNotice.chatId(in: url, current: nil) == nil
            && AttentionNotice.chatId(in: other, current: "p1") == "c1"
            && AttentionNotice.chatId(in: other, current: nil) == nil
            && AttentionNotice.chatId(in: oldPlain, current: "p2") == "c1"
    }

    private static func card(_ status: CardStatus) -> InboxCard {
        InboxCard(
            id: "c1", title: "t", projectId: nil, projectName: nil, agent: .claude, status: status,
            stepsDone: 0, stepsTotal: 0, activeAtMs: 0, waitingSinceMs: nil, ask: nil, failReason: nil,
            changes: nil, unread: false, pinned: false
        )
    }

    private static func shelfCounts() -> Bool {
        let shelved = InboxSnapshot(
            revision: 1, connection: .connected, updating: false, serverNewer: false,
            cards: [card(.idle)], shelf: [card(.working)], away: nil
        )
        let quiet = InboxSnapshot(
            revision: 1, connection: .connected, updating: false, serverNewer: false,
            cards: [card(.idle)], shelf: [card(.done)], away: nil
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
