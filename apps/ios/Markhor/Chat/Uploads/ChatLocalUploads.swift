import UIKit

/* what the phone already holds for an image still going up */
@MainActor
final class ChatLocalUploads {
    private var items: [String: ComposerPickedItem] = [:]

    func keep(_ item: ComposerPickedItem, for id: String) {
        items[id] = item
    }

    func item(_ id: String) -> ComposerPickedItem? {
        items[id]
    }

    func drop(_ id: String) {
        items[id] = nil
    }

    var ids: [String] { Array(items.keys) }
}

enum ChatLocalImage {
    /* the shown size is 96 pt; 3x covers every screen */
    static let thumbEdge = 288

    static func thumbnail(_ item: ComposerPickedItem) -> UIImage? {
        guard item.mime.hasPrefix("image/") else {
            return nil
        }

        switch item {
        case .bytes(let data, _, _): return ChatImageDecode.image(data: data, maxEdge: thumbEdge)
        case .file(let url, _, _): return ChatImageDecode.image(atPath: url.path, maxEdge: thumbEdge)
        }
    }

    static func picture(_ item: ComposerPickedItem) -> ChatGalleryPicture? {
        switch item {
        case .bytes(let data, _, _): ChatImageDecode.picture(data: data)
        case .file(let url, _, _): ChatImageDecode.picture(atPath: url.path)
        }
    }
}
