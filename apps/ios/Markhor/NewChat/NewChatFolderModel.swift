import Foundation

@MainActor
final class NewChatFolderModel: ObservableObject {
    private let client: MarkhorClient
    @Published private(set) var page: FolderPage?
    @Published private(set) var loading = false
    @Published private(set) var opening = false
    @Published private(set) var error: String?

    init(client: MarkhorClient) {
        self.client = client
    }

    var title: String {
        guard let path = page?.path, !path.isEmpty else {
            return "Home"
        }

        return path.split(separator: "/").last.map(String.init) ?? path
    }

    /* home itself is too broad for a project */
    var canUse: Bool {
        canGoUp && !opening
    }

    var canGoUp: Bool {
        page?.path.isEmpty == false
    }

    func load(path: String = "") async {
        loading = true
        error = nil

        do {
            page = try await client.browseFolders(path: path, cursor: nil)
        } catch {
            CoreLog.failed("new-chat-browse", error)
            self.error = userMessage(for: error)
        }

        loading = false
    }

    func enter(_ name: String) async {
        let path = page?.path ?? ""

        await load(path: path.isEmpty ? name : "\(path)/\(name)")
    }

    func goUp() async {
        let parts = page?.path.split(separator: "/").dropLast() ?? []

        await load(path: parts.joined(separator: "/"))
    }

    func loadMore() async {
        guard let current = page, let cursor = current.nextCursor, !loading else {
            return
        }

        loading = true

        do {
            var next = try await client.browseFolders(path: current.path, cursor: cursor)

            next.entries = current.entries + next.entries
            page = next
        } catch {
            CoreLog.failed("new-chat-browse", error)
            self.error = userMessage(for: error)
        }

        loading = false
    }

    func open() async -> ProjectOption? {
        guard let path = page?.absolutePath, !opening else {
            return nil
        }

        opening = true
        error = nil
        defer { opening = false }

        do {
            return try await client.openFolder(absolutePath: path)
        } catch {
            CoreLog.failed("new-chat-open-folder", error)
            self.error = userMessage(for: error)
            return nil
        }
    }
}
