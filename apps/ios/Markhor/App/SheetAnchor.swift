import UIKit

/* closures hold it; sheet lifetime */
final class SheetAnchor {
    weak var sheet: UIViewController?

    var isLive: Bool {
        guard let sheet else {
            return false
        }

        return sheet.presentingViewController != nil && !sheet.isBeingDismissed
    }

    /* late finish only touches its own sheet */
    func completion(open: @escaping (String) -> Void) -> (String) -> Void {
        { id in
            guard self.isLive else {
                return
            }

            self.sheet?.dismiss(animated: true)
            open(id)
        }
    }

    func cancel() {
        sheet?.dismiss(animated: true)
    }
}
