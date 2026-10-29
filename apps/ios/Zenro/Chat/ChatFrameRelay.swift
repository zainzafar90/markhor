/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

/* many core changes collapse into one pull per display frame */
@MainActor
final class ChatFrameRelay {
    private var link: CADisplayLink?
    private var pending: ChatPulls = []
    private let deliver: (ChatPulls) -> Void

    init(deliver: @escaping (ChatPulls) -> Void) {
        self.deliver = deliver
    }

    func request(_ change: ChatPulls) {
        pending.formUnion(change)

        guard link == nil else {
            return
        }

        let next = CADisplayLink(target: ChatFrameTarget(self), selector: #selector(ChatFrameTarget.tick))

        next.add(to: .main, forMode: .common)
        link = next
    }

    func stop() {
        link?.invalidate()
        link = nil
        pending = []
    }

    fileprivate func tick() {
        let batch = pending

        pending = []
        link?.invalidate()
        link = nil

        if !batch.isEmpty {
            deliver(batch)
        }
    }
}

/* display links retain their target */
private final class ChatFrameTarget: NSObject {
    private weak var relay: ChatFrameRelay?

    init(_ relay: ChatFrameRelay) {
        self.relay = relay
    }

    @objc func tick() {
        MainActor.assumeIsolated { relay?.tick() }
    }
}
