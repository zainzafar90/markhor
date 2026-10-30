import UIKit

/* the closures hold it, so it lives as long as the sheet that owns them */
final class SheetAnchor {
    weak var sheet: UIViewController?

    var isLive: Bool {
        guard let sheet else {
            return false
        }

        return sheet.presentingViewController != nil && !sheet.isBeingDismissed
    }

    /* a late finish only touches the sheet that started it */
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
