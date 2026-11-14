import Foundation

struct ChatImageEntry: Equatable {
    let url: URL
    let size: Int
    let used: Date
}

enum ChatImageEviction {
    /* least recently used first, only as many as the cap needs */
    static func victims(_ entries: [ChatImageEntry], cap: Int) -> [ChatImageEntry] {
        var total = entries.reduce(0) { $0 + $1.size }
        var gone: [ChatImageEntry] = []

        for entry in entries.sorted(by: older) where total > cap {
            gone.append(entry)
            total -= entry.size
        }

        return gone
    }

    private static func older(_ left: ChatImageEntry, _ right: ChatImageEntry) -> Bool {
        left.used == right.used ? left.url.lastPathComponent < right.url.lastPathComponent : left.used < right.used
    }
}
