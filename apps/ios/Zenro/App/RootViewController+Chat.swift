import UIKit

/* one open chat, shown in whichever layout is current */
extension RootViewController {
    func openChat(id: String) {
        if openChatId == id, topViewController is ChatViewController {
            return
        }

        do {
            let chat = try makeChat(id)

            openChatId = id

            if isCollapsed {
                phoneStack.pushViewController(chat, animated: true)
            } else {
                chatColumn.setViewControllers([chat], animated: false)
            }
        } catch {
            CoreLog.failed("open-chat", error)
            ToastView.show(userMessage(for: error), in: topViewController?.view ?? view)
        }
    }

    private func makeChat(_ id: String) throws -> ChatViewController {
        try ChatViewController(model: model, conversationId: id, showsBack: isCollapsed)
    }

    /* a layout switch rebuilds the chat for the other container */
    func rebuildForLayout() {
        let chat = openChatId.flatMap { try? makeChat($0) }

        if isCollapsed {
            phoneStack.setViewControllers([phoneDeck].compactMap { $0 } + [chat].compactMap { $0 }, animated: false)
        } else {
            chatColumn.setViewControllers([chat ?? ChatPlaceholderViewController()], animated: false)
        }

        if chat == nil {
            openChatId = nil
        }
    }
}

extension RootViewController: UISplitViewControllerDelegate {
    func splitViewControllerDidCollapse(_ svc: UISplitViewController) {
        rebuildForLayout()
    }

    func splitViewControllerDidExpand(_ svc: UISplitViewController) {
        rebuildForLayout()
    }

    func splitViewController(
        _ svc: UISplitViewController,
        topColumnForCollapsingToProposedTopColumn proposedTopColumn: UISplitViewController.Column
    ) -> UISplitViewController.Column {
        .compact
    }
}

extension RootViewController: UINavigationControllerDelegate {
    func navigationController(_ navigationController: UINavigationController, didShow viewController: UIViewController, animated: Bool) {
        if navigationController === phoneStack, viewController is DeckViewController {
            openChatId = nil
        }
    }
}
