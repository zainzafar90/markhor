import UIKit

extension ChatViewModel {
    func attach(_ items: [ComposerPickedItem]) {
        items.forEach { start($0, id: newAttachmentId()) }
    }

    /* the tile shows now; the upload runs behind it */
    private func start(_ item: ComposerPickedItem, id: String) {
        let target = current

        target.locals.keep(item, for: id)
        target.staged.append(StagedAttachment(
            id: id, name: item.name, isImage: item.mime.hasPrefix("image/"), thumbnail: item.thumbnail,
            phase: .uploading(sent: 0, total: 0)
        ))
        target.refreshComposer()
        target.decodeLocal(id, item)
        target.upload(item, id: id)
    }

    /* off the main thread; the same cache key serves the server copy later */
    private func decodeLocal(_ id: String, _ item: ComposerPickedItem) {
        Task { @MainActor [weak self] in
            let image = await Task.detached(priority: .userInitiated) { ChatLocalImage.thumbnail(item) }.value

            guard let self, let image else {
                return
            }

            thumbnails.store(image, for: galleryAttachmentKey(id: id))
            image.jpegData(compressionQuality: 0.8).map { keep($0, id) }

            if let at = staged.firstIndex(where: { $0.id == id }) {
                staged[at].thumbnail = image
                refreshComposer()
            }
        }
    }

    func upload(_ item: ComposerPickedItem, id: String) {
        Task { @MainActor [weak self, core] in
            do {
                _ = try await BackgroundWork.run("upload") { [core] in try await uploadPicked(item, core: core, id: id) }
                self?.current.locals.drop(id)
            } catch {
                CoreLog.failed("upload", error)
                self?.tellUnretryable(error)
            }

            self?.current.refreshComposer()
        }
    }

    /* a file that can never go up needs words; a dropped network does not */
    private func tellUnretryable(_ error: Error) {
        guard case CoreError.Invalid = error else {
            return
        }

        current.onProblem(userMessage(for: error))
    }

    func retryUpload(_ id: String) {
        guard let item = current.locals.item(id) else {
            return
        }

        current.upload(item, id: id)
    }

    func unstage(_ id: String) {
        staged.removeAll { $0.id == id }
        locals.drop(id)
        refreshComposer()
        run("remove-attachment") { [core] in try await core.removeAttachment(id) }
    }

    /* a held send the person gave up on */
    func discardWaiting(_ commandId: String) {
        _ = core.cancelWaiting(commandId)
    }
}

func uploadPicked(_ item: ComposerPickedItem, core: ChatCore, id: String? = nil) async throws -> String {
    switch item {
    case .bytes(let data, let name, let mime):
        try await core.upload(bytes: data, name: name, mime: mime, thumbnail: mime.hasPrefix("image/") ? ComposerThumbnail.jpeg(data: data) : nil, id: id)
    case .file(let url, let name, let mime):
        try await core.upload(path: url.path, name: name, mime: mime, thumbnail: mime.hasPrefix("image/") ? ComposerThumbnail.jpeg(url: url) : nil, id: id)
    }
}
