import UIKit

/* decoded bytes bound it; a memory warning empties it */
@MainActor
final class ChatThumbnailCache {
    static let costLimit = 64 * 1024 * 1024
    private let images = NSCache<NSString, UIImage>()
    private var stored: Set<String> = []
    private var warning: NSObjectProtocol?

    init() {
        images.totalCostLimit = Self.costLimit
        warning = NotificationCenter.default.addObserver(
            forName: UIApplication.didReceiveMemoryWarningNotification, object: nil, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.clear() }
        }
    }

    deinit {
        warning.map(NotificationCenter.default.removeObserver)
    }

    func image(_ key: String) -> UIImage? {
        images.object(forKey: key as NSString)
    }

    func store(_ image: UIImage, for key: String) {
        images.setObject(image, forKey: key as NSString, cost: Self.cost(of: image))
        stored.insert(key)
    }

    func clear() {
        images.removeAllObjects()
        stored = []
    }

    /* keys still held; the gallery lists only these */
    var loadedKeys: [String] {
        stored = stored.filter { images.object(forKey: $0 as NSString) != nil }

        return Array(stored)
    }

    /* decoded bytes, not file size */
    static func cost(of image: UIImage) -> Int {
        if let cg = image.cgImage {
            return cg.bytesPerRow * cg.height
        }

        return Int(image.size.width * image.size.height * image.scale * image.scale * 4)
    }
}
