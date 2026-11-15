import Foundation

/* the list follows the chat while the sheet is open */
final class ChatArtifactsModel: ObservableObject {
    @Published private(set) var list = ArtifactList(shown: [], changed: [], count: 0, more: 0)
    /* the chat diff's files; nil until a reader is set */
    var fetch: (() async throws -> [ChangedFile])?
    private var rows: [ChatRow] = []
    private var changes: [ChangedFile] = []
    private var signature: [String] = []
    private var fetchedFor: Int?
    private var loading = false

    /* only user, file-card and tool rows reach the core, and only on change */
    func update(from store: ChatRowStore, running: Bool) {
        let next = store.keys.compactMap { key -> ChatRow? in
            guard let row = store.row(key) else {
                return nil
            }

            switch row.body {
            case .user, .fileCard, .toolGroup: return row
            default: return nil
            }
        }
        let marks = next.map { "\($0.key)#\($0.revision)" }

        if marks != signature {
            signature = marks
            rows = next
            rebuild()
        }

        if !running, fetchedFor != Self.editCount(rows) {
            Task { await reload() }
        }
    }

    /* idle chats and a fresh sheet read the diff again */
    @MainActor
    func reload() async {
        guard let fetch, !loading else {
            return
        }

        loading = true
        fetchedFor = Self.editCount(rows)
        defer { loading = false }

        do {
            changes = try await fetch()
            rebuild()
        } catch is CancellationError {
            return
        } catch {
            NSLog("Artifacts: changes failed: %@", String(describing: type(of: error)))
        }
    }

    private func rebuild() {
        list = artifactList(rows: rows, changes: changes)
    }

    private static func editCount(_ rows: [ChatRow]) -> Int {
        rows.reduce(0) { total, row in
            guard case .toolGroup(_, let tools, _, _) = row.body else {
                return total
            }

            return total + tools.reduce(0) { $0 + $1.edits.count }
        }
    }
}
