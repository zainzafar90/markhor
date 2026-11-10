import UIKit

extension RootViewController {
    func openChat(serverId: String, id: String) {
        let key = DeckCardKey.make(serverId: serverId, id: id)

        if openChatId == key, topViewController is ChatViewController {
            return
        }

        do {
            let chat = try makeChat(serverId, id)

            if isCollapsed {
                phoneStack.pushViewController(chat, animated: true)
            } else {
                chatColumn.setViewControllers([chat], animated: false)
            }

            openChatId = key
        } catch {
            CoreLog.failed("open-chat", error)
            ToastView.show(userMessage(for: error), in: topViewController?.view ?? view)
        }
    }

    private func makeChat(_ serverId: String, _ id: String) throws -> ChatViewController {
        try ChatViewController(model: model, serverId: serverId, conversationId: id, showsBack: isCollapsed)
    }

    /* every chat controller in either container */
    private var shownChats: [ChatViewController] {
        (phoneStack.viewControllers + chatColumn.viewControllers).compactMap { $0 as? ChatViewController }
    }

    func refreshInspector() {
        inspector.show(chatColumn.viewControllers.compactMap { $0 as? ChatViewController }.last { $0.viewModel.key == openChatId }?.viewModel)
    }

    /* a removed server's chats cannot stay open */
    func closeChats(of serverId: String) {
        let gone = shownChats.filter { $0.viewModel.serverId == serverId }

        guard !gone.isEmpty else {
            return
        }

        let stays: (UIViewController) -> Bool = { shown in !gone.contains { $0 === shown } }

        gone.forEach { $0.shutDown() }
        phoneStack.setViewControllers(phoneStack.viewControllers.filter(stays), animated: true)

        if !chatColumn.viewControllers.allSatisfy(stays) {
            chatColumn.setViewControllers([ChatPlaceholderViewController()], animated: false)
        }

        openChatId = shownChats.last?.viewModel.key
    }

    /* layout switch rebuilds chat with same composer */
    func rebuildForLayout() {
        let key = openChatId
        let old = shownChats
        let shown = old.last { $0.viewModel.key == key }?.viewModel
        let carry = shown?.carried()

        old.forEach { $0.shutDown() }
        phoneStack.setViewControllers([phoneDeck].compactMap { $0 }, animated: false)
        chatColumn.setViewControllers([ChatPlaceholderViewController()], animated: false)

        let chat = shown.flatMap { try? makeChat($0.serverId, $0.conversationId) }

        if let chat, let carry {
            chat.viewModel.resume(carry)
        }

        if isCollapsed {
            phoneStack.setViewControllers([phoneDeck].compactMap { $0 } + [chat].compactMap { $0 }, animated: false)
        } else if let chat {
            chatColumn.setViewControllers([chat], animated: false)
        }

        openChatId = chat == nil ? nil : key
        syncDecks()
    }

    /* only the inbox in view applies updates */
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

        openChatId = (viewController as? ChatViewController)?.viewModel.key
    }
}
