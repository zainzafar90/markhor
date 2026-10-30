import Foundation

enum ChatRowChange: Equatable {
    case reset
    case delta(prepended: Bool, updated: [String])
}

/* applies a RowDelta exactly as the core contract orders it */
struct ChatRowStore {
    private(set) var keys: [String] = []
    private(set) var rows: [String: ChatRow] = [:]
    private(set) var revision: UInt64 = 0

    mutating func rebuild(keys: [String], rows fetched: [ChatRow], revision: UInt64) {
        self.keys = keys
        rows = Dictionary(fetched.map { ($0.key, $0) }, uniquingKeysWith: { _, last in last })
        self.revision = revision
    }

    mutating func apply(_ delta: RowDelta, fetch: ([String]) -> [ChatRow]) -> ChatRowChange {
        if delta.reset {
            return .reset
        }

        let hadRows = !keys.isEmpty

        removeKeys(delta.removed)

        for insert in delta.inserted.sorted(by: { $0.index < $1.index }) {
            keys.insert(insert.key, at: min(Int(insert.index), keys.count))
        }

        store(fetch(delta.inserted.map(\.key) + delta.updated))
        revision = delta.revision

        let prepended = hadRows && delta.inserted.contains { $0.index == 0 }

        return .delta(prepended: prepended, updated: delta.updated)
    }

    func row(_ key: String) -> ChatRow? {
        rows[key]
    }

    private mutating func removeKeys(_ removed: [String]) {
        let gone = Set(removed)

        keys.removeAll { gone.contains($0) }
        gone.forEach { rows[$0] = nil }
    }

    private mutating func store(_ fetched: [ChatRow]) {
        fetched.forEach { rows[$0.key] = $0 }
    }
}
