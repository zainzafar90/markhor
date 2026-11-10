import UIKit

extension RootViewController {
    /* wide layouts already show the inbox beside the chat */
    func showInbox() {
        if presentedViewController != nil {
            dismiss(animated: true)
        }

        if isCollapsed {
            phoneStack.popToRootViewController(animated: true)
        }
    }
}
