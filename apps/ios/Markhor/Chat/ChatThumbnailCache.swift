import UIKit

/* bounded: the system drops the oldest first */
@MainActor
final class ChatThumbnailCache {
    private let images = NSCache<NSString, UIImage>()

    init() {
        images.countLimit = 64
        images.totalCostLimit = 8 * 1024 * 1024
    }

    func image(_ id: String) -> UIImage? {
        images.object(forKey: id as NSString)
    }

    func store(_ image: UIImage, for id: String) {
        images.setObject(image, forKey: id as NSString, cost: Int(image.size.width * image.size.height * 4))
    }
}
