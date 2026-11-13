import Foundation

enum NewProjectKind: String, CaseIterable {
    case folder = "New folder"
    case clone = "Clone from URL"
}

@MainActor
final class NewChatProjectModel: ObservableObject {
    private let model: AppModel
    private let serverId: String
    private let ticket: String?
    private var running: MarkhorClient?
    @Published var kind = NewProjectKind.folder
    @Published var name = ""
    @Published var url = ""
    @Published var parent = ""
    @Published private(set) var working = false
    @Published private(set) var progress = ""
    @Published private(set) var error: String?

    init(model: AppModel, serverId: String, ticket: String?) {
        self.model = model
        self.serverId = serverId
        self.ticket = ticket
    }

    var canSubmit: Bool {
        guard !working else {
            return false
        }

        return kind == .folder ? !name.trimmingCharacters(in: .whitespaces).isEmpty : !url.trimmingCharacters(in: .whitespaces).isEmpty
    }

    var buttonTitle: String {
        switch (kind, working) {
        case (.folder, false): "Create project"
        case (.folder, true): "Creating…"
        case (.clone, false): "Clone project"
        case (.clone, true): "Cloning…"
        }
    }

    func cancel() async {
        guard let client = running else {
            return
        }

        do {
            try await client.cancelClone()
        } catch {
            CoreLog.failed("new-chat-cancel-clone", error)
        }
    }

    func submit() async -> ProjectOption? {
        guard canSubmit else {
            return nil
        }

        working = true
        error = nil
        defer { working = false }

        do {
            let client = try model.client(for: serverId, ticket: ticket)

            let owner = UUID()

            running = client
            model.onCloneProgress = (owner, { [weak self] in self?.progress = client.cloneProgress() })
            defer {
                if model.onCloneProgress?.owner == owner {
                    model.onCloneProgress = nil
                }
                running = nil
                progress = ""
            }

            return kind == .folder
                ? try await client.createProject(name: name)
                : try await client.cloneProject(url: url, name: name, parent: parent)
        } catch CoreError.Cancelled {
            return nil
        } catch {
            CoreLog.failed("new-chat-add-project", error)
            self.error = userMessage(for: error)
            return nil
        }
    }
}
