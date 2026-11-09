import UIKit

extension ChatViewModel {
    func attach(_ items: [ComposerPickedItem]) {
        for item in items {
            Task { @MainActor in
                do {
                    let id = try await BackgroundWork.run("upload") { [core] in try await upload(item, core: core) }

                    let target = current

                    target.staged.append(StagedAttachment(id: id, name: item.name, isImage: item.mime.hasPrefix("image/"), thumbnail: item.thumbnail))
                    target.refreshComposer()
                } catch {
                    CoreLog.failed("upload", error)
                    onProblem(userMessage(for: error))
                }
            }
        }
    }

    func unstage(_ id: String) {
        staged.removeAll { $0.id == id }
        refreshComposer()
        run("remove-attachment") { [core] in try await core.removeAttachment(id) }
    }

    private func upload(_ item: ComposerPickedItem, core: ChatCore) async throws -> String {
        switch item {
        case .bytes(let data, let name, let mime):
            try await core.upload(bytes: data, name: name, mime: mime, thumbnail: mime.hasPrefix("image/") ? ComposerThumbnail.jpeg(data: data) : nil)
        case .file(let url, let name, let mime):
            try await core.upload(path: url.path, name: name, mime: mime, thumbnail: mime.hasPrefix("image/") ? ComposerThumbnail.jpeg(url: url) : nil)
        }
    }
}
