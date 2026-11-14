import CryptoKit
import Foundation

enum ChatImageVariant: String, CaseIterable {
    case thumbnail = "t"
    case content = "c"
}

/* environment + attachment id + variant; never a project file */
struct ChatImageKey: Equatable {
    let environment: String
    let id: String
    let variant: ChatImageVariant

    /* ids come from a server: only plain id characters reach a path */
    init?(environment: String, id: String, variant: ChatImageVariant) {
        guard !environment.isEmpty, Self.isPlain(id) else {
            return nil
        }

        self.environment = environment
        self.id = id
        self.variant = variant
    }

    var directory: String {
        Self.directory(of: environment)
    }

    var fileName: String {
        "\(id)-\(variant.rawValue)"
    }

    static func directory(of environment: String) -> String {
        SHA256.hash(data: Data(environment.utf8)).prefix(8).map { String(format: "%02x", $0) }.joined()
    }

    private static func isPlain(_ id: String) -> Bool {
        !id.isEmpty && id.count <= 64 && id.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "-") }
    }
}
