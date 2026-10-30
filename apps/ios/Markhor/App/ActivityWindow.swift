import UIKit

/* reports touches and key presses so the core can tell a quiet half hour from use */
final class ActivityWindow: UIWindow {
    var onInput: (() -> Void)?
    private var last: CFAbsoluteTime = 0

    /* a hardware keyboard is use too */
    static func counts(_ type: UIEvent.EventType) -> Bool {
        type == .touches || type == .presses
    }

    override func sendEvent(_ event: UIEvent) {
        let now = CFAbsoluteTimeGetCurrent()

        if Self.counts(event.type), now - last >= 1 {
            last = now
            onInput?()
        }

        super.sendEvent(event)
    }
}
