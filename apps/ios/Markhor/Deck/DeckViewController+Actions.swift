import UIKit

/* nothing here can allow (X4) */
extension DeckViewController: UICollectionViewDelegate {
    func collectionView(_ collectionView: UICollectionView, shouldHighlightItemAt indexPath: IndexPath) -> Bool {
        switch dataSource.itemIdentifier(for: indexPath) {
        case .header?, .away?, .devicesHeader?, .devices?: false
        default: true
        }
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
            await self?.model.perform("mark-seen") { try await self?.model.client(for: card.serverId).markSeen(conversationId: card.id, ticket: self?.model.ticket(for: card.serverId)) }
        }])
    }

    func trailingSwipe(_ path: IndexPath) -> UISwipeActionsConfiguration? {
        guard let card = card(at: path) else {
            return nil
        }

        let isShelved = shelved.contains(card.key)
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
                    try await self?.model.client(for: card.serverId).unshelve(conversationId: card.id, ticket: self?.model.ticket(for: card.serverId))
                } else {
                    try await self?.model.client(for: card.serverId).shelve(conversationId: card.id, ticket: self?.model.ticket(for: card.serverId))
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
            identifier: card.key as NSString,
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
                Task { await self?.model.perform("mark-seen") { try await self?.model.client(for: card.serverId).markSeen(conversationId: card.id, ticket: self?.model.ticket(for: card.serverId)) } }
            })
        }

        items.append(keepAction(card))

        return UIMenu(children: items)
    }

    private func keepAction(_ card: InboxCard) -> UIAction {
        let kept = model.fleet.isKeptOnDeck(serverId: card.serverId, conversationId: card.id)

        return UIAction(title: kept ? "Allow shelving" : "Keep on Deck", image: (kept ? LucideIcon.archive : LucideIcon.check).image) { [weak self] _ in
            Haptics.tick()
            Task { @MainActor in
                self?.toast(await self?.model.setKeepOnDeck(card, !kept))
            }
        }
    }

    private func open(_ key: String) {
        if let card = cards[key] {
            actions.chat(card)
        }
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
