import UIKit

extension ChatTranscriptController {
    func showsReplyActions(_ key: String) -> Bool {
        let keys = viewModel.store.keys

        guard let index = keys.lastIndex(of: key), let body = viewModel.store.row(key)?.body else {
            return false
        }

        let store = viewModel.store
        let later = keys[(index + 1)...].lazy.compactMap { store.row($0)?.body }

        return ChatReplyRules.showsActions(body, later: later, running: viewModel.composer.running)
    }

    /* the old closing reply loses its row when the turn goes on */
    func refreshReplyActions() {
        let present = Set(dataSource.snapshot().itemIdentifiers)
        let stale = viewModel.store.keys.suffix(24).filter { key in
            present.contains(key) && showsReplyActions(key) != replyActionKeys.contains(key)
        }

        guard !stale.isEmpty else {
            return
        }

        var snapshot = dataSource.snapshot()

        snapshot.reconfigureItems(Array(stale))
        dataSource.apply(snapshot, animatingDifferences: false)
    }
}
