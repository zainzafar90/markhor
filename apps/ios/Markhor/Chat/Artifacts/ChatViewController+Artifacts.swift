import UIKit

extension ChatViewController {
    func refreshArtifacts() {
        artifacts.update(from: viewModel.store)
        composer.artifacts.show(count: artifacts.entries.count)
    }

    func showArtifacts() {
        let actions = ChatArtifactActions(
            thumbnail: { [weak self] in await self?.viewModel.projectThumbnail($0) },
            open: { [weak self] in self?.openArtifact($0) },
            jump: { [weak self] in self?.jumpToArtifact($0) }
        )
        let sheet = ChatArtifactsSheet(model: artifacts, actions: actions, close: { [weak self] in self?.dismissTop() })

        SheetPresenter.present(sheet, from: self, detents: [.medium(), .large()])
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

    private func jumpToArtifact(_ entry: ArtifactEntry) {
        dismissTop()
        transcript.reveal(entry.rowKey)
    }
}
