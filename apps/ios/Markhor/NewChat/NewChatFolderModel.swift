import Foundation

@MainActor
final class NewChatFolderModel: ObservableObject {
    private let model: AppModel
    private let serverId: String
    private let ticket: String?
    @Published private(set) var page: FolderPage?
    @Published private(set) var loading = false
    @Published private(set) var opening = false
    @Published private(set) var error: String?
    private var navigation = 0

    init(model: AppModel, serverId: String, ticket: String?) {
        self.model = model
        self.serverId = serverId
        self.ticket = ticket
    }

    var title: String {
        guard let path = page?.path, !path.isEmpty else {
            return "Home"
        }

        return path.split(separator: "/").last.map(String.init) ?? path
    }

    /* home itself is too broad for a project */
    var canUse: Bool {
        canGoUp && !opening && !loading
    }

    var canGoUp: Bool {
        page?.path.isEmpty == false
    }

    func load(path: String = "") async {
        navigation += 1

        let mine = navigation

        loading = true
        error = nil

        do {
            let next = try await model.client(for: serverId, ticket: ticket).browseFolders(path: path, cursor: nil)

            guard mine == navigation else {
                return
            }

            page = next
        } catch {
            guard mine == navigation else {
                return
            }

            CoreLog.failed("new-chat-browse", error)
            self.error = userMessage(for: error)
        }

        loading = false
    }

    /* a late open must not change the choice */
    func leave() {
        navigation += 1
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

        let mine = navigation

        loading = true

        do {
            var next = try await model.client(for: serverId, ticket: ticket).browseFolders(path: current.path, cursor: cursor)

            guard mine == navigation else {
                return
            }

            next.entries = current.entries + next.entries
            page = next
        } catch {
            guard mine == navigation else {
                return
            }

            CoreLog.failed("new-chat-browse", error)
            self.error = userMessage(for: error)
        }

        loading = false
    }

    func open() async -> ProjectOption? {
        guard let path = page?.absolutePath, !opening else {
            return nil
        }

        let mine = navigation

        opening = true
        error = nil
        defer { opening = false }

        do {
            let project = try await model.client(for: serverId, ticket: ticket).openFolder(absolutePath: path)

            return mine == navigation ? project : nil
        } catch {
            CoreLog.failed("new-chat-open-folder", error)
            self.error = userMessage(for: error)
            return nil
        }
    }
}
