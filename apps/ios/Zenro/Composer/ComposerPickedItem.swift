import UIKit
import UniformTypeIdentifiers

enum ComposerPickedItem {
    case bytes(Data, name: String, mime: String)
    case file(URL, name: String, mime: String)

    var name: String {
        switch self {
        case .bytes(_, let name, _), .file(_, let name, _): name
        }
    }

    var mime: String {
        switch self {
        case .bytes(_, _, let mime), .file(_, _, let mime): mime
        }
    }

    var thumbnail: UIImage? {
        guard case .bytes(let data, _, _) = self else {
            return nil
        }

        return UIImage(data: data)?.preparingThumbnail(of: CGSize(width: 96, height: 96))
    }

    static func mime(for type: UTType?) -> String {
        type?.preferredMIMEType ?? "application/octet-stream"
    }
}
