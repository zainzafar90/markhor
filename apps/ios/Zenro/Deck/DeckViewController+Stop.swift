import UIKit

/* stopping a run asks first, then calls the core */
extension DeckViewController {
    func confirmStop(_ card: InboxCard) {
        let alert = UIAlertController(title: "Stop this run?", message: card.title, preferredStyle: .alert)

        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: "Stop", style: .destructive) { [weak self] _ in
            self?.stop(card)
        })
        SheetPresenter.top(of: self).present(alert, animated: true)
    }

    private func stop(_ card: InboxCard) {
        Haptics.stop()
        Task { @MainActor in
            let message = await model.perform("stop-run") { [client = model.client] in
                try await client.stopRun(conversationId: card.id)
            }

            toast(message)
        }
    }
}
