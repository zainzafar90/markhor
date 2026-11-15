import Foundation

extension ChatViewModel {
    /* nil: no notice; the decision and words live in the core */
    func cacheLine(now: Date = Date()) -> String? {
        cacheNoticeText(
            agent: header.agent, lastModelAt: header.lastModelAt, contextTokens: header.contextTokens,
            nowMs: Int64(now.timeIntervalSince1970 * 1000), dismissedFor: cacheDismissedFor
        )
    }

    /* waved away until the next model activity */
    func dismissCacheNotice() {
        cacheDismissedFor = header.lastModelAt
        refreshComposer()
    }

    /* queued like a message, as typing /compact would */
    func compactFirst() {
        dismissCacheNotice()
        run("compact") { [core] in
            _ = try await core.send(text: "/compact", ids: [], mode: .queue, runId: nil)
        }
    }
}
