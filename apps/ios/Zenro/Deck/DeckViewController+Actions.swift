import UIKit

/* nothing here can allow (X4) */
extension DeckViewController: UICollectionViewDelegate {
    func collectionView(_ collectionView: UICollectionView, shouldHighlightItemAt indexPath: IndexPath) -> Bool {
        if case .header? = dataSource.itemIdentifier(for: indexPath) {
            return false
        }

        return true
    }

    func collectionView(_ collectionView: UICollectionView, didSelectItemAt indexPath: IndexPath) {
        collectionView.deselectItem(at: indexPath, animated: true)

        switch dataSource.itemIdentifier(for: indexPath) {
        case .shelfToggle:
            shelfOpen.toggle()
            Haptics.tick()
            apply(model.snapshot, connection: model.connection, usage: model.usage)
        case .card(let id):
            open(id)
        default:
            break
        }
    }

    func leadingSwipe(_ path: IndexPath) -> UISwipeActionsConfiguration? {
        guard let card = card(at: path), card.unread else {
            return nil
        }

        return UISwipeActionsConfiguration(actions: [action("Mark seen", .eye) { [weak self] in
            await self?.model.perform("mark-seen") { try await self?.model.client.markSeen(conversationId: card.id) }
        }])
    }

    func trailingSwipe(_ path: IndexPath) -> UISwipeActionsConfiguration? {
        guard let card = card(at: path) else {
            return nil
        }

        let isShelved = shelved.contains(card.id)
        var actions = [shelveAction(card, isShelved: isShelved)]

        if card.status == .working {
            actions.append(stopAction(card))
        }

        return UISwipeActionsConfiguration(actions: actions)
    }

    private func shelveAction(_ card: InboxCard, isShelved: Bool) -> UIContextualAction {
        action(isShelved ? "Unshelve" : "Shelve", .archive) { [weak self] in
            await self?.model.perform("shelve") {
                if isShelved {
                    try await self?.model.client.unshelve(conversationId: card.id)
                } else {
                    try await self?.model.client.shelve(conversationId: card.id)
                }
            }
        }
    }

    private func stopAction(_ card: InboxCard) -> UIContextualAction {
        let stop = UIContextualAction(style: .destructive, title: "Stop") { [weak self] _, _, done in
            self?.confirmStop(card)
            done(true)
        }

        stop.image = LucideIcon.close.image
        stop.backgroundColor = .r4(\.failed)
        return stop
    }

    func collectionView(
        _ collectionView: UICollectionView, contextMenuConfigurationForItemAt indexPath: IndexPath, point: CGPoint
    ) -> UIContextMenuConfiguration? {
        guard let card = card(at: indexPath) else {
            return nil
        }

        return UIContextMenuConfiguration(
            identifier: card.id as NSString,
            previewProvider: { DeckPeekController(card: card) },
            actionProvider: { [weak self] _ in self?.peekMenu(card) }
        )
    }

    private func peekMenu(_ card: InboxCard) -> UIMenu {
        var items: [UIMenuElement] = []

        if card.ask != nil {
            items.append(UIAction(title: "Review", image: LucideIcon.shieldAlert.image) { [weak self] _ in
                self?.actions.review(card)
            })
        }

        if card.status == .working {
            items.append(UIAction(title: "Stop", image: LucideIcon.close.image, attributes: .destructive) { [weak self] _ in
                self?.confirmStop(card)
            })
        }

        if card.unread {
            items.append(UIAction(title: "Mark seen", image: LucideIcon.eye.image) { [weak self] _ in
                Task { await self?.model.perform("mark-seen") { try await self?.model.client.markSeen(conversationId: card.id) } }
            })
        }

        return UIMenu(children: items)
    }

    private func open(_ id: String) {
        guard let card = cards[id] else {
            return
        }

        if card.ask != nil {
            actions.review(card)
            return
        }

        toast("Chats open in the next update.")
    }

    private func action(_ title: String, _ icon: LucideIcon, _ work: @escaping () async -> String?) -> UIContextualAction {
        let action = UIContextualAction(style: .normal, title: title) { [weak self] _, _, done in
            Haptics.tick()
            Task { @MainActor in
                self?.toast(await work())
                done(true)
            }
        }

        action.image = icon.image
        action.backgroundColor = .r4(\.raised)
        return action
    }
}
