import Foundation

enum NewChatCreation {
    @MainActor
    static func run(
        model: AppModel,
        server: String,
        ticket: String?,
        projectId: String?,
        agent: AgentKind,
        text: String,
        choices: NewChatChoices
    ) async throws -> (id: String, note: String?) {
        let (id, note) = try await BackgroundWork.run("new-chat") { [model, ticket, projectId, text] in
            let client = try model.client(for: server, ticket: ticket)
            let id = try await client
                .createChatWith(projectId: projectId, agent: agent, text: text, attachmentIds: [], choices: choices)

            return (id, client.takeBaseNote(chatId: id))
        }

        return (id, note)
    }
}
