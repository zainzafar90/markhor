import ImageIO
import UIKit

enum ChatImageDecode {
    /* bounds memory for a full-size photo */
    static let maxEdge = 2400

    static func image(atPath path: String, maxEdge: Int = ChatImageDecode.maxEdge) -> UIImage? {
        let url = URL(fileURLWithPath: path) as CFURL
        let open = [kCGImageSourceShouldCache: false] as CFDictionary

        guard let source = CGImageSourceCreateWithURL(url, open) else {
            return nil
        }

        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            /* file is deleted right after */
            kCGImageSourceShouldCacheImmediately: true,
            kCGImageSourceThumbnailMaxPixelSize: maxEdge,
        ]

        guard let cg = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary) else {
            return nil
        }

        return UIImage(cgImage: cg)
    }
}
