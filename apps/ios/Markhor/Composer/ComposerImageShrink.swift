import ImageIO
import UIKit

enum ComposerImageShrink {
    /* Claude refuses inline images over 5 MiB */
    static let overBytes = 5 * 1024 * 1024
    static let maxEdge = 2000
    /* same ceiling as the web shrink path */
    static let maxSourceBytes = 50 * 1024 * 1024
    /* ported from T3 Code (MIT): apps/web/src/lib/imageCompression.ts */
    private static let qualities: [CGFloat] = [0.92, 0.85, 0.78, 0.68]
    private static let scales: [CGFloat] = [1, 0.75, 0.55]

    /* gifs stay as they are */
    static func needs(mime: String, bytes: Int) -> Bool {
        mime.hasPrefix("image/") && mime != "image/gif" && bytes > overBytes
    }

    static func readable(bytes: Int) -> Bool {
        bytes <= maxSourceBytes
    }

    /* a jpeg of at most 5 MiB, or nil */
    static func shrink(_ data: Data) -> Data? {
        let options = [kCGImageSourceShouldCache: false] as CFDictionary

        guard let source = CGImageSourceCreateWithData(data as CFData, options) else {
            return nil
        }

        let thumb: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: maxEdge,
        ]

        guard let cg = CGImageSourceCreateThumbnailAtIndex(source, 0, thumb as CFDictionary) else {
            return nil
        }

        let base = UIImage(cgImage: cg)

        for scale in scales {
            let size = CGSize(width: max(1, (base.size.width * scale).rounded()), height: max(1, (base.size.height * scale).rounded()))
            let format = UIGraphicsImageRendererFormat.default()

            format.scale = 1

            let image = scale == 1 ? base : UIGraphicsImageRenderer(size: size, format: format).image { _ in
                base.draw(in: CGRect(origin: .zero, size: size))
            }

            for quality in qualities {
                if let jpeg = image.jpegData(compressionQuality: quality), jpeg.count <= overBytes {
                    return jpeg
                }
            }
        }

        return nil
    }

    static func jpegName(_ name: String) -> String {
        (name as NSString).deletingPathExtension + ".jpg"
    }
}
