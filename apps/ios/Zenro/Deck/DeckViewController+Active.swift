import UIKit

extension DeckViewController {
    /* the inbox now in view catches up and keeps the other's shelf state */
    func activate(inheriting other: DeckViewController?) {
        if let other {
            shelfOpen = other.shelfOpen
        }

        isActive = true

        guard dataSource != nil else {
            return
        }

        apply(model.snapshot, connection: model.connection, usage: model.usage)
    }
}
