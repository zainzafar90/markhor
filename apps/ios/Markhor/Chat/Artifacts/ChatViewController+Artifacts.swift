import UIKit

extension ChatViewController {
    func refreshArtifacts() {
        if artifacts.fetch == nil {
            artifacts.fetch = readChangedFiles()
        }

        artifacts.update(from: viewModel.store, running: viewModel.composer.running)
        composer.artifacts.show(count: Int(artifacts.list.count))
    }

    func showArtifacts() {
        let actions = ChatArtifactActions(
            thumbnail: { [weak self] in await self?.viewModel.projectThumbnail($0) },
            open: { [weak self] in self?.openArtifact($0) },
            jump: { [weak self] in self?.jumpToArtifact(row: $0.rowKey) },
            openChanged: { [weak self] in self?.showDiff(opening: $0.path) },
            jumpChanged: { [weak self] in self?.jumpToArtifact(row: $0.rowKey) }
        )
        let sheet = ChatArtifactsSheet(model: artifacts, actions: actions, close: { [weak self] in self?.dismissTop() })

        SheetPresenter.present(sheet, from: self, detents: [.medium(), .large()])
    }

    private func readChangedFiles() -> () async throws -> [ChangedFile] {
        let chat = viewModel.conversationId
        let serverId = viewModel.serverId
        let model = model

        return {
            let ticket = model.ticket(for: serverId)

            return try await model.client(for: serverId).chatChangedFiles(conversationId: chat, ticket: ticket)
        }
    }

    private func openArtifact(_ entry: ArtifactEntry) {
        if entry.page {
            playPage(path: entry.path)
        } else if entry.kind == .image {
            openProjectImage(entry.path, name: entry.name)
        } else {
            showFiles(opening: entry.path)
        }
    }

    private func jumpToArtifact(row: String?) {
        guard let row else {
            return
        }

        dismissTop()
        transcript.reveal(row)
    }
}
