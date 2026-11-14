import Foundation

/* the list follows the chat while the sheet is open */
final class ChatArtifactsModel: ObservableObject {
    @Published private(set) var entries: [ArtifactEntry] = []
    private var signature: [String] = []

    /* only user and file-card rows reach the core, and only on change */
    func update(from store: ChatRowStore) {
        let rows = store.keys.compactMap { key -> ChatRow? in
            guard let row = store.row(key) else {
                return nil
            }

            switch row.body {
            case .user, .fileCard: return row
            default: return nil
            }
        }
        let next = rows.map { "\($0.key)#\($0.revision)" }

        guard next != signature else {
            return
        }

        signature = next
        entries = artifactEntries(rows: rows)
    }
}
