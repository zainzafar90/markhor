import UIKit

/* cached thumbnail now, full bytes only on request */
struct ChatGalleryLoader {
    var thumb: (GalleryItem) -> UIImage?
    var full: (GalleryItem) async throws -> ChatGalleryPicture

    @MainActor
    static func make(model: ChatViewModel) -> ChatGalleryLoader {
        ChatGalleryLoader(
            thumb: { model.thumbnails.image($0.key) },
            full: { item in
                switch item.source {
                case .attachment(let id): return try await model.fullImage(id)
                case .project(let path): return try await model.fullProjectImage(path)
                }
            }
        )
    }
}
