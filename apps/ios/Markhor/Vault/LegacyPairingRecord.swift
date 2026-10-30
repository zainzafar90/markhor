import Foundation

enum LegacyPairingRecord {
    static let originAccount = "paired-server"

    private struct Record: Encodable {
        let origin: String
        let token: String?

        func encode(to encoder: Encoder) throws {
            var container = encoder.container(keyedBy: Keys.self)

            try container.encode(origin, forKey: .origin)
            try container.encode(token, forKey: .token)
        }

        enum Keys: String, CodingKey {
            case origin
            case token
        }
    }

    static func make(origin: String, token: String?) throws -> String {
        let encoder = JSONEncoder()

        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]

        let data = try encoder.encode(Record(origin: origin, token: token))

        guard let text = String(data: data, encoding: .utf8) else {
            throw VaultError.Corrupt(reason: "Cannot encode the pairing.")
        }

        return text
    }
}
