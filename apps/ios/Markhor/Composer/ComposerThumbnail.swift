import ImageIO
import UIKit

enum ComposerThumbnail {
    /* server refuses thumbnails over 30 KiB */
    static let maxBytes = 30 * 1024
    static let maxEdge = 320
    private static let qualities: [CGFloat] = [0.8, 0.65, 0.5, 0.35]

    static func jpeg(data: Data) -> Data? {
        CGImageSourceCreateWithData(data as CFData, [kCGImageSourceShouldCache: false] as CFDictionary).flatMap(jpeg)
    }

    static func jpeg(url: URL) -> Data? {
        CGImageSourceCreateWithURL(url as CFURL, [kCGImageSourceShouldCache: false] as CFDictionary).flatMap(jpeg)
    }

    /* a small bounded jpeg, or nil when unreadable */
    private static func jpeg(_ source: CGImageSource) -> Data? {
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: maxEdge,
        ]

        guard let cg = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary) else {
            return nil
        }

        let image = UIImage(cgImage: cg)

        return qualities.lazy.compactMap { image.jpegData(compressionQuality: $0) }.first { $0.count <= maxBytes }
    }
}
