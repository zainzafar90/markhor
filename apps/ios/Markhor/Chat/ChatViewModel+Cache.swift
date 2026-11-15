import Foundation

extension ChatViewModel {
    /* nil: no notice; the decision and words live in the core */
    func cacheNoticeView(now: Date = Date()) -> CacheNoticeView? {
        cacheNotice(
            agent: header.agent, lastModelAt: header.lastModelAt, contextTokens: header.contextTokens,
            nowMs: Int64(now.timeIntervalSince1970 * 1000), dismissedFor: cacheDismissedFor,
            mode: model.idleModes[serverId]
        )
    }

    /* the server's compact setting, once per server */
    func loadIdleMode() {
        guard model.idleModes[serverId] == nil else {
            return
        }

        Task { [weak self] in
            guard let self, await model.idleMode(of: serverId) != nil else {
                return
            }

            refreshComposer()
        }
    }

    /* waved away until the next model activity */
    func dismissCacheNotice() {
        cacheDismissedFor = header.lastModelAt
        refreshComposer()
    }

    /* the next message goes out as is */
    func sendWithoutCompacting() {
        core.skipIdleCompactionOnce()
        dismissCacheNotice()
    }

    /* queued like a message, as typing /compact would */
    func compactFirst() {
        dismissCacheNotice()
        run("compact") { [core] in
            _ = try await core.send(text: "/compact", ids: [], mode: .queue, runId: nil)
        }
    }
}
