import UIKit

extension ChatViewModel {
    func thumbnail(_ id: String) async -> UIImage? {
        let key = galleryAttachmentKey(id: id)

        if let hit = thumbnails.image(key) {
            return hit
        }

        if let item = locals.item(id) {
            return await localThumbnail(item, key: key)
        }

        let image: UIImage?

        if let kept = await diskThumbnail(id) {
            image = kept
        } else {
            image = await fetchedThumbnail(id)
        }

        if let image {
            thumbnails.store(image, for: key)
        }

        return image
    }

    private func diskThumbnail(_ id: String) async -> UIImage? {
        guard let key = ChatImageKey(environment: serverId, id: id, variant: .thumbnail) else {
            return nil
        }

        return await Task.detached(priority: .userInitiated) {
            ChatImageDisk.shared.data(key).flatMap { ChatImageDecode.image(data: $0, maxEdge: ChatLocalImage.thumbEdge) }
        }.value
    }

    private func fetchedThumbnail(_ id: String) async -> UIImage? {
        do {
            let data = try await core.thumbnail(id)

            keep(data, id)

            return await Task.detached(priority: .userInitiated) {
                ChatImageDecode.image(data: data, maxEdge: ChatLocalImage.thumbEdge)
            }.value
        } catch CoreError.Rejected(404, _, _, _) {
            return await boundedImage(id)
        } catch {
            CoreLog.failed("thumbnail", error)

            return nil
        }
    }

    func keep(_ data: Data, _ id: String) {
        guard let key = ChatImageKey(environment: serverId, id: id, variant: .thumbnail) else {
            return
        }

        Task.detached(priority: .utility) { ChatImageDisk.shared.store(data, key: key) }
    }

    /* images uploaded before thumbnails existed have none */
    private func boundedImage(_ id: String) async -> UIImage? {
        do {
            let file = try await contentFile(id)

            defer { if file.temporary { removeTemporary(file.url.path) } }

            let image = await Task.detached(priority: .userInitiated) {
                ChatImageDecode.image(atPath: file.url.path, maxEdge: ChatLocalImage.thumbEdge)
            }.value

            image?.jpegData(compressionQuality: 0.8).map { keep($0, id) }

            return image
        } catch {
            CoreLog.failed("thumbnail-fallback", error)

            return nil
        }
    }

    /* the content variant on disk, downloaded once; ids never change */
    private func contentFile(_ id: String) async throws -> (url: URL, temporary: Bool) {
        let key = ChatImageKey(environment: serverId, id: id, variant: .content)

        if let key, let hit = ChatImageDisk.shared.fileURL(key) {
            return (hit, false)
        }

        let temp = FileManager.default.temporaryDirectory.appendingPathComponent("view-\(UUID().uuidString)")

        try await core.saveAttachment(id, to: temp.path)

        if let key, let kept = ChatImageDisk.shared.adopt(temp, key: key) {
            return (kept, false)
        }

        return (temp, true)
    }

    /* an image still going up opens from the phone's own copy */
    private func localThumbnail(_ item: ComposerPickedItem, key: String) async -> UIImage? {
        let image = await Task.detached(priority: .userInitiated) { ChatLocalImage.thumbnail(item) }.value

        if let image {
            thumbnails.store(image, for: key)
        }

        return image
    }

    /* the only full-size decode; off the main thread */
    func fullImage(_ id: String) async throws -> ChatGalleryPicture {
        if let item = locals.item(id),
           let local = await Task.detached(priority: .userInitiated, operation: { ChatLocalImage.picture(item) }).value {
            return local
        }

        let file = try await contentFile(id)

        defer { if file.temporary { removeTemporary(file.url.path) } }

        let picture = await Task.detached(priority: .userInitiated) { ChatImageDecode.picture(atPath: file.url.path) }.value

        guard let picture else {
            throw CoreError.Invalid(reason: "This image could not be opened.")
        }

        return picture
    }

    private func removeTemporary(_ path: String) {
        guard FileManager.default.fileExists(atPath: path) else {
            return
        }

        do {
            try FileManager.default.removeItem(atPath: path)
        } catch {
            CoreLog.failed("remove-temporary-image", error)
        }
    }
}
