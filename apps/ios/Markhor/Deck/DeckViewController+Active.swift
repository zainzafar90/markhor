import UIKit

extension DeckViewController {
    /* the inbox now in view catches up and keeps the other's shelf state */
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

    /* the same place in the list, as far as this list reaches */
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
