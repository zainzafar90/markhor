import UIKit

extension ChatViewModel {
    func thumbnail(_ id: String) async -> UIImage? {
        if let hit = thumbnails.image(id) {
            return hit
        }

        let image: UIImage?

        do {
            image = UIImage(data: try await core.thumbnail(id))
        } catch CoreError.Rejected(404, _, _, _) {
            image = await boundedImage(id)
        } catch {
            CoreLog.failed("thumbnail", error)

            return nil
        }

        if let image {
            thumbnails.store(image, for: id)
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

    func fullImage(_ id: String) async throws -> UIImage {
        let path = FileManager.default.temporaryDirectory.appendingPathComponent("view-\(UUID().uuidString)").path

        defer { removeTemporary(path) }

        try await core.saveAttachment(id, to: path)

        guard let image = ChatImageDecode.image(atPath: path) else {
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
