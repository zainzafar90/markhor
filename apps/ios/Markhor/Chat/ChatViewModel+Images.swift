import UIKit

extension ChatViewModel {
    func thumbnail(_ id: String) async -> UIImage? {
        let key = galleryAttachmentKey(id: id)

        if let hit = thumbnails.image(key) {
            return hit
        }

        let image: UIImage?

        if let item = locals.item(id) {
            return await localThumbnail(item, key: key)
        }

        do {
            image = UIImage(data: try await core.thumbnail(id))
        } catch CoreError.Rejected(404, _, _, _) {
            image = await boundedImage(id)
        } catch {
            CoreLog.failed("thumbnail", error)

            return nil
        }

        if let image {
            thumbnails.store(image, for: key)
        }

        return image
    }

    /* images uploaded before thumbnails existed have none */
    private func boundedImage(_ id: String) async -> UIImage? {
        let path = FileManager.default.temporaryDirectory.appendingPathComponent("view-\(UUID().uuidString)").path

        defer { removeTemporary(path) }

        do {
            try await core.saveAttachment(id, to: path)
        } catch {
            CoreLog.failed("thumbnail-fallback", error)

            return nil
        }

        return ChatImageDecode.image(atPath: path, maxEdge: ComposerThumbnail.maxEdge)
    }

    /* an image still going up opens from the phone's own copy */
    private func localThumbnail(_ item: ComposerPickedItem, key: String) async -> UIImage? {
        let image = await Task.detached(priority: .userInitiated) { ChatLocalImage.thumbnail(item) }.value

        if let image {
            thumbnails.store(image, for: key)
        }

        return image
    }

    func fullImage(_ id: String) async throws -> ChatGalleryPicture {
        if let item = locals.item(id),
           let local = await Task.detached(priority: .userInitiated, operation: { ChatLocalImage.picture(item) }).value {
            return local
        }

        let path = FileManager.default.temporaryDirectory.appendingPathComponent("view-\(UUID().uuidString)").path

        defer { removeTemporary(path) }

        try await core.saveAttachment(id, to: path)

        guard let image = ChatImageDecode.picture(atPath: path) else {
            throw CoreError.Invalid(reason: "This image could not be opened.")
        }

        return image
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
