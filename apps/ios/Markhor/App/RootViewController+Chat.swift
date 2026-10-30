import UIKit

/* one open chat, shown in whichever layout is current */
extension RootViewController {
    func openChat(id: String) {
        if openChatId == id, topViewController is ChatViewController {
            return
        }

        do {
            let chat = try makeChat(id)

            if isCollapsed {
                phoneStack.pushViewController(chat, animated: true)
            } else {
                chatColumn.setViewControllers([chat], animated: false)
            }

            openChatId = id
        } catch {
            CoreLog.failed("open-chat", error)
            ToastView.show(userMessage(for: error), in: topViewController?.view ?? view)
        }
    }

    private func makeChat(_ id: String) throws -> ChatViewController {
        try ChatViewController(model: model, conversationId: id, showsBack: isCollapsed)
    }

    /* every chat controller in either container */
    private var shownChats: [ChatViewController] {
        (phoneStack.viewControllers + chatColumn.viewControllers).compactMap { $0 as? ChatViewController }
    }

    /* a layout switch closes the old chat, then rebuilds it with the same composer */
    func rebuildForLayout() {
        let id = openChatId
        let old = shownChats
        let carry = old.last { $0.viewModel.conversationId == id }?.viewModel.carried()

        old.forEach { $0.shutDown() }
        phoneStack.setViewControllers([phoneDeck].compactMap { $0 }, animated: false)
        chatColumn.setViewControllers([ChatPlaceholderViewController()], animated: false)

        let chat = id.flatMap { try? makeChat($0) }

        if let chat, let carry {
            chat.viewModel.resume(carry)
        }

        if isCollapsed {
            phoneStack.setViewControllers([phoneDeck].compactMap { $0 } + [chat].compactMap { $0 }, animated: false)
        } else if let chat {
            chatColumn.setViewControllers([chat], animated: false)
        }

        openChatId = chat == nil ? nil : id
        syncDecks()
    }

    /* only the inbox in view applies updates, and it keeps the other's shelf */
    func syncDecks() {
        let (active, idle) = isCollapsed ? (phoneDeck, tabletDeck) : (tabletDeck, phoneDeck)

        idle?.isActive = false
        active?.activate(inheriting: idle)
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
        guard navigationController === phoneStack, isCollapsed else {
            return
        }

        openChatId = (viewController as? ChatViewController)?.viewModel.conversationId
    }
}
