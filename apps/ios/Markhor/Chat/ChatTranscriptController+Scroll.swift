import UIKit

struct ChatScrollAnchor {
    let key: String
    let offset: CGFloat
}

extension ChatTranscriptController: UICollectionViewDelegate {
    func scrollViewDidScroll(_ scrollView: UIScrollView) {
        let distance = distanceFromBottom()

        if scrollView.isDragging || scrollView.isDecelerating {
            following = distance < 48
        }

        refreshJump()

        if scrollView.contentOffset.y < 900, scrollView.contentSize.height > 0 {
            viewModel.loadOlder()
        }
    }

    func distanceFromBottom() -> CGFloat {
        let inset = collectionView.adjustedContentInset
        let visibleBottom = collectionView.contentOffset.y + collectionView.bounds.height - inset.bottom

        return collectionView.contentSize.height - visibleBottom
    }

    func captureAnchor() -> ChatScrollAnchor? {
        let paths = collectionView.indexPathsForVisibleItems.sorted()

        guard let path = paths.first, let key = dataSource.itemIdentifier(for: path),
              let attributes = collectionView.layoutAttributesForItem(at: path)
        else {
            return nil
        }

        return ChatScrollAnchor(key: key, offset: attributes.frame.minY - collectionView.contentOffset.y)
    }

    func restore(_ anchor: ChatScrollAnchor) {
        collectionView.layoutIfNeeded()

        guard let path = dataSource.indexPath(for: anchor.key),
              let attributes = collectionView.layoutAttributesForItem(at: path)
        else {
            return
        }

        collectionView.contentOffset.y = attributes.frame.minY - anchor.offset
    }

    /* the toggled row keeps its place; rows above never move */
    func reconfigureInPlace(_ key: String) {
        guard let path = dataSource.indexPath(for: key),
              let top = collectionView.layoutAttributesForItem(at: path)?.frame.minY
        else {
            reconfigure(key)
            return
        }

        let anchor = ChatScrollAnchor(key: key, offset: top - collectionView.contentOffset.y)

        following = false
        reconfigure(key)
        restore(anchor)
    }

    func collectionView(
        _ collectionView: UICollectionView, contextMenuConfigurationForItemAt indexPath: IndexPath, point: CGPoint
    ) -> UIContextMenuConfiguration? {
        guard let key = dataSource.itemIdentifier(for: indexPath),
              let body = viewModel.store.row(key)?.body,
              let text = ChatPlainText.of(body)
        else {
            return nil
        }

        return UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { _ in
            let copy = UIAction(title: "Copy", image: LucideIcon.copy.image) { _ in
                UIPasteboard.general.string = text
                Haptics.tick()
            }

            return UIMenu(children: [ChatUserMeta.menuAction(for: body)].compactMap { $0 } + [copy] + [SpeechMenu.action(key: key, body: body)].compactMap { $0 })
        }
    }
}
