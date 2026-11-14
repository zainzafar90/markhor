import UIKit

enum ChatFileCardRules {
    /* fixed before the image loads: no layout shift */
    static let tileSize = CGSize(width: 280, height: 180)
    static let tileEdge = 840
    static let maxImageBytes: UInt64 = 8 * 1024 * 1024

    static func sizeText(_ bytes: UInt64) -> String {
        ByteCountFormatter.string(fromByteCount: Int64(clamping: bytes), countStyle: .file)
    }

    /* the server serves images up to the cap */
    static func loadsAsImage(_ file: FileCardFile) -> Bool {
        file.kind == .image && file.size <= maxImageBytes
    }
}
