import SwiftUI
import UIKit

extension ChatViewController {
    func showFiles(opening path: String? = nil) {
        let chat = viewModel.conversationId
        let serverId = viewModel.serverId
        let ticket = model.ticket(for: serverId)
        let model = model
        let sheet = FilesSheet(
            model: FilesModel(
                listFolder: { try await model.client(for: serverId).chatFolder(conversationId: chat, folder: $0, ticket: ticket) },
                readFile: { try await model.client(for: serverId).chatFile(conversationId: chat, path: $0, ticket: ticket) }
            ),
            opening: path,
            close: { [weak self] in self?.dismissTop() }
        )

        SheetPresenter.present(sheet, from: self, detents: [.large()])
    }
}
