import SwiftUI
import UIKit

enum SheetPresenter {
    @discardableResult
    static func present<Content: View>(
        _ content: Content,
        from host: UIViewController,
        detents: [UISheetPresentationController.Detent] = [.large()],
        fullScreen: Bool = false,
        locked: Bool = false
    ) -> UIViewController {
        let controller = UIHostingController(rootView: content)

        controller.view.backgroundColor = .r4(\.ground)
        controller.isModalInPresentation = locked

        if fullScreen {
            controller.modalPresentationStyle = .fullScreen
        } else if let sheet = controller.sheetPresentationController {
            sheet.detents = detents
            sheet.prefersGrabberVisible = true
            sheet.prefersScrollingExpandsWhenScrolledToEdge = false
        }

        top(of: host).present(controller, animated: true)

        return controller
    }

    static func top(of host: UIViewController) -> UIViewController {
        var top = host

        while let next = top.presentedViewController, !next.isBeingDismissed {
            top = next
        }

        return top
    }
}
