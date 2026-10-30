import UIKit

/* reports touches so the core can tell a quiet half hour from use */
final class ActivityWindow: UIWindow {
    var onInput: (() -> Void)?
    private var last: CFAbsoluteTime = 0

    override func sendEvent(_ event: UIEvent) {
        let now = CFAbsoluteTimeGetCurrent()

        if event.type == .touches, now - last >= 1 {
            last = now
            onInput?()
        }

        super.sendEvent(event)
    }
}
