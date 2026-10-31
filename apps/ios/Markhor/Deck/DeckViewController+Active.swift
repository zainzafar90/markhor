import UIKit

extension DeckViewController {
    /* inbox in view catches up, keeps shelf state */
    func activate(inheriting other: DeckViewController?) {
        let offset = other.flatMap { $0.isViewLoaded ? $0.collectionView.contentOffset : nil }

        if let other {
            shelfOpen = other.shelfOpen
        }

        isActive = true

        guard dataSource != nil else {
            return
        }

        apply(model.snapshot, connection: model.connection, usage: model.usage)

        if let offset {
            keepScroll(offset)
        }
    }

    private func keepScroll(_ offset: CGPoint) {
        guard isViewLoaded else {
            return
        }

        collectionView.layoutIfNeeded()

        let top = -collectionView.adjustedContentInset.top
        let bottom = max(top, collectionView.contentSize.height - collectionView.bounds.height + collectionView.adjustedContentInset.bottom)

        collectionView.contentOffset = CGPoint(x: offset.x, y: min(max(offset.y, top), bottom))
    }
}
