import UIKit

extension ChatViewModel {
    func thumbnail(_ id: String) async -> UIImage? {
        if let hit = thumbnails.image(id) {
            return hit
        }

        do {
            let data = try await core.thumbnail(id)

            guard let image = UIImage(data: data) else {
                return nil
            }

            thumbnails.store(image, for: id)

            return image
        } catch {
            CoreLog.failed("thumbnail", error)

            return nil
        }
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
