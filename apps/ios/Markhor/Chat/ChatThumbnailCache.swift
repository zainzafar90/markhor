import UIKit

/* bounded: the system drops the oldest first */
@MainActor
final class ChatThumbnailCache {
    private let images = NSCache<NSString, UIImage>()
    private var stored: Set<String> = []

    init() {
        images.countLimit = 64
        images.totalCostLimit = 8 * 1024 * 1024
    }

    func image(_ key: String) -> UIImage? {
        images.object(forKey: key as NSString)
    }

    func store(_ image: UIImage, for key: String) {
        images.setObject(image, forKey: key as NSString, cost: Int(image.size.width * image.size.height * 4))
        stored.insert(key)
    }

    /* keys still held; the gallery lists only these */
    var loadedKeys: [String] {
        stored = stored.filter { images.object(forKey: $0 as NSString) != nil }

        return Array(stored)
    }
}
