import ImageIO
import UIKit

/* natural is the file's pixel size; image may be smaller */
struct ChatGalleryPicture {
    let image: UIImage
    let natural: CGSize
}

extension ChatImageDecode {
    /* tall shots keep their width so actual width stays sharp */
    static func edgeLimit(natural: CGSize) -> Int {
        let long = max(natural.width, natural.height)
        let short = min(natural.width, natural.height)

        guard short > 0 else {
            return maxEdge
        }

        let wanted = Int((min(short, 1200) * long / short).rounded(.up))

        return min(Int(long), max(maxEdge, min(wanted, 12000)))
    }

    static func picture(atPath path: String) -> ChatGalleryPicture? {
        CGImageSourceCreateWithURL(URL(fileURLWithPath: path) as CFURL, [kCGImageSourceShouldCache: false] as CFDictionary)
            .flatMap(picture(from:))
    }

    static func picture(data: Data) -> ChatGalleryPicture? {
        CGImageSourceCreateWithData(data as CFData, [kCGImageSourceShouldCache: false] as CFDictionary)
            .flatMap(picture(from:))
    }

    private static func picture(from source: CGImageSource) -> ChatGalleryPicture? {
        guard let natural = naturalSize(of: source) else {
            return nil
        }

        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            /* file is deleted right after */
            kCGImageSourceShouldCacheImmediately: true,
            kCGImageSourceThumbnailMaxPixelSize: edgeLimit(natural: natural),
        ]

        return CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
            .map { ChatGalleryPicture(image: UIImage(cgImage: $0), natural: natural) }
    }

    /* orientation applied, so a rotated photo reports upright */
    private static func naturalSize(of source: CGImageSource) -> CGSize? {
        guard let info = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let width = info[kCGImagePropertyPixelWidth] as? CGFloat,
              let height = info[kCGImagePropertyPixelHeight] as? CGFloat,
              width > 0, height > 0
        else {
            return nil
        }

        let turned = [5, 6, 7, 8].contains(info[kCGImagePropertyOrientation] as? Int ?? 1)

        return turned ? CGSize(width: height, height: width) : CGSize(width: width, height: height)
    }
}
