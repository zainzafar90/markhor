import os

/* run with -selftest; logs one pass or fail line */
enum ChatRowStoreSelfTest {
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "selftest")

    static func run() {
        let failures = checks().filter { !$0.passed }.map(\.name)

        if failures.isEmpty {
            log.notice("selftest pass")
        } else {
            log.error("selftest FAIL \(failures.joined(separator: ","), privacy: .public)")
        }
    }

    private static func checks() -> [(name: String, passed: Bool)] {
        [("reset", resetFlags()), ("removed-then-inserted", removeThenInsert()), ("prepend", prepend()), ("updated-in-place", updatedInPlace())]
    }

    private static func row(_ key: String, _ text: String = "") -> ChatRow {
        ChatRow(key: key, revision: 1, body: .notice(text: text))
    }

    private static func delta(
        _ revision: UInt64, reset: Bool = false, inserted: [(String, UInt32)] = [], updated: [String] = [], removed: [String] = []
    ) -> RowDelta {
        RowDelta(
            revision: revision, reset: reset, total: 0, keys: [],
            inserted: inserted.map { RowInsert(key: $0.0, index: $0.1) }, updated: updated, removed: removed
        )
    }

    private static func seeded() -> ChatRowStore {
        var store = ChatRowStore()

        store.rebuild(keys: ["a", "b", "c"], rows: [row("a"), row("b"), row("c")], revision: 1)
        return store
    }

    private static func resetFlags() -> Bool {
        var store = seeded()

        return store.apply(delta(2, reset: true)) { _ in [] } == .reset
    }

    private static func removeThenInsert() -> Bool {
        var store = seeded()
        let change = store.apply(delta(2, inserted: [("d", 1), ("e", 2)], removed: ["b"])) { $0.map { row($0) } }

        return store.keys == ["a", "d", "e", "c"] && store.row("b") == nil && change == .delta(prepended: false, updated: [])
    }

    private static func prepend() -> Bool {
        var store = seeded()
        let change = store.apply(delta(2, inserted: [("x", 0), ("y", 1)])) { $0.map { row($0) } }

        return store.keys == ["x", "y", "a", "b", "c"] && change == .delta(prepended: true, updated: [])
    }

    private static func updatedInPlace() -> Bool {
        var store = seeded()
        let change = store.apply(delta(2, updated: ["b"])) { $0.map { row($0, "new") } }

        return store.keys == ["a", "b", "c"] && store.row("b") == row("b", "new") && change == .delta(prepended: false, updated: ["b"])
    }
}
