import SwiftUI
import UIKit

extension ChatViewController {
    func showDiff() {
        let chat = viewModel.conversationId
        let serverId = viewModel.serverId
        let ticket = model.ticket(for: serverId)
        let model = model
        let fetch: () async throws -> DiffView = {
            try await model.client(for: serverId).chatDiff(conversationId: chat, ticket: ticket)
        }
        let sheet = DiffSheet(model: DiffModel(fetch: fetch), close: { [weak self] in self?.dismissTop() })

        SheetPresenter.present(sheet, from: self, detents: [.large()])
    }
}
