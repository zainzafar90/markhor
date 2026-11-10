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
        let diffModel = DiffModel(fetch: fetch)
        let git = DiffGitModel(
            commitAll: { try await model.client(for: serverId).chatCommitAll(conversationId: chat, message: $0, answer: $1, ticket: ticket) },
            push: { try await model.client(for: serverId).chatPush(conversationId: chat, answer: $0, ticket: ticket) },
            changed: { await diffModel.load() }
        )
        let sheet = DiffSheet(model: diffModel, git: git, close: { [weak self] in self?.dismissTop() })

        SheetPresenter.present(sheet, from: self, detents: [.large()])
    }
}
