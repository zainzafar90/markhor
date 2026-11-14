import UIKit

extension ChatViewModel {
    /* tile-sized; cached by path like thumbnails */
    func projectThumbnail(_ path: String) async -> UIImage? {
        let key = "file:\(path)"

        if let hit = thumbnails.image(key) {
            return hit
        }

        do {
            let data = try await core.projectImage(path)

            guard let image = ChatImageDecode.image(data: data, maxEdge: ChatFileCardRules.tileEdge) else {
                return nil
            }

            thumbnails.store(image, for: key)

            return image
        } catch {
            CoreLog.failed("project-image", error)

            return nil
        }
    }

    func fullProjectImage(_ path: String) async throws -> UIImage {
        let data = try await core.projectImage(path)

        guard let image = ChatImageDecode.image(data: data, maxEdge: ChatImageDecode.maxEdge) else {
            throw CoreError.Invalid(reason: "This image could not be opened.")
        }

        return image
    }

    func sendClosingReply(_ blockId: String, index: Int) {
        Task { @MainActor in
            do {
                try await core.sendClosingReply(blockId, index: index)
            } catch {
                CoreLog.failed("closing-reply", error)
                onProblem(userMessage(for: error))
            }
        }
    }
}
