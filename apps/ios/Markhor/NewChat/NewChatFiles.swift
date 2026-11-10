import UIKit

/* what the chat is made from; its files stay with it */
struct NewChatFileScope {
    let server: String
    let ticket: String?
    let projectId: String?
    let agent: AgentKind
    let acpAgent: String?
    let choices: NewChatChoices
}

/* files added before the first message */
@MainActor
final class NewChatFiles: ObservableObject {
    @Published private(set) var staged: [StagedAttachment] = []
    @Published private(set) var uploading = 0
    let picker = ComposerAttachmentPicker()
    private let model: AppModel
    private var home: (server: String, ticket: String?, chat: String)?
    private var closed = false

    init(model: AppModel) {
        self.model = model
    }

    var ids: [String] { staged.map(\.id) }

    func present(scope: @escaping () -> NewChatFileScope?, onProblem: @escaping (String) -> Void) {
        guard let host = UIApplication.shared.keyWindowController else {
            return
        }

        picker.onProblem = onProblem
        picker.onPick = { [weak self] items in
            guard let scope = scope() else {
                return
            }

            self?.attach(items, scope: scope, onProblem: onProblem)
        }
        picker.present(from: host)
    }

    private func attach(_ items: [ComposerPickedItem], scope: NewChatFileScope, onProblem: @escaping (String) -> Void) {
        for item in items {
            uploading += 1

            Task { @MainActor in
                defer { uploading -= 1 }

                do {
                    let (id, chat) = try await BackgroundWork.run("upload") { [model] in try await Self.upload(item, scope: scope, model: model) }

                    guard !closed else {
                        drop(chat: chat, server: scope.server, ticket: scope.ticket, keeping: nil)
                        return
                    }

                    home = (scope.server, scope.ticket, chat)
                    staged.append(StagedAttachment(id: id, name: item.name, isImage: item.mime.hasPrefix("image/"), thumbnail: item.thumbnail))
                } catch {
                    CoreLog.failed("new-chat-upload", error)
                    onProblem(userMessage(for: error))
                }
            }
        }
    }

    /* the chat is made first, then the file goes up as in any chat */
    private nonisolated static func upload(_ item: ComposerPickedItem, scope: NewChatFileScope, model: AppModel) async throws -> (id: String, chat: String) {
        let client = try model.client(for: scope.server, ticket: scope.ticket)
        let chat = try await client.newChatForFiles(projectId: scope.projectId, agent: scope.agent, acpAgent: scope.acpAgent, choices: scope.choices)
        let core = try ChatCore(client: client, conversationId: chat, ticket: scope.ticket)

        return (try await uploadPicked(item, core: core), chat)
    }

    func discard(keeping used: String?) {
        closed = true

        guard let home else {
            return
        }

        self.home = nil
        staged = []
        drop(chat: home.chat, server: home.server, ticket: home.ticket, keeping: used)
    }

    private func drop(chat: String, server: String, ticket: String?, keeping used: String?) {
        Task { [model] in
            do {
                try await model.client(for: server, ticket: ticket)
                    .dropStagedChat(staged: chat, used: used, ticket: ticket)
            } catch {
                CoreLog.failed("new-chat-drop-staged", error)
            }
        }
    }

    func unstage(_ id: String, onProblem: @escaping (String) -> Void) {
        staged.removeAll { $0.id == id }

        guard let home else {
            return
        }

        Task { [model] in
            do {
                let core = try ChatCore(client: try model.client(for: home.server, ticket: home.ticket), conversationId: home.chat, ticket: home.ticket)

                try await core.removeAttachment(id)
            } catch {
                CoreLog.failed("new-chat-remove-file", error)
                await onProblem(userMessage(for: error))
            }
        }
    }
}

extension UIApplication {
    var keyWindowController: UIViewController? {
        connectedScenes.compactMap { $0 as? UIWindowScene }.flatMap(\.windows).first { $0.isKeyWindow }?.rootViewController
    }
}
