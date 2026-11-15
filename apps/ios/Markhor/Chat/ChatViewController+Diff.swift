import SwiftUI
import UIKit

extension ChatViewController {
    func showDiff(opening path: String? = nil) {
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
        let branch = DiffBranchModel(
            list: { try await model.client(for: serverId).chatBranches(conversationId: chat, search: $0, ticket: ticket) },
            change: { step in
                let client = try await model.client(for: serverId)

                switch step {
                case .switchTo(let name): return try await client.chatSwitchBranch(conversationId: chat, name: name, ticket: ticket)
                case .create(let name): return try await client.chatCreateBranch(conversationId: chat, name: name, ticket: ticket)
                }
            },
            idle: { !git.busy },
            changed: {
                git.dismissQuestion()
                await diffModel.load()
            }
        )
        let sheet = DiffSheet(model: diffModel, git: git, branch: branch, opening: path, close: { [weak self] in self?.dismissTop() })

        SheetPresenter.present(sheet, from: self, detents: [.large()])
    }
}
