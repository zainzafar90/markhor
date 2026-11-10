import Foundation

enum NewChatCreation {
    @MainActor
    static func run(
        model: AppModel,
        server: String,
        ticket: String?,
        projectId: String?,
        agent: AgentKind,
        acpAgent: String?,
        text: String,
        attachmentIds: [String],
        choices: NewChatChoices
    ) async throws -> (id: String, note: String?) {
        let (id, note) = try await BackgroundWork.run("new-chat") { [model, ticket, projectId, text, acpAgent, attachmentIds] in
            let client = try model.client(for: server, ticket: ticket)
            let id = try await create(client, projectId: projectId, agent: agent, acpAgent: acpAgent, text: text, attachmentIds: attachmentIds, choices: choices)

            return (id, client.takeBaseNote(chatId: id))
        }

        return (id, note)
    }

    /* an ACP chat names its agent; the rest name a kind */
    private static func create(
        _ client: MarkhorClient, projectId: String?, agent: AgentKind, acpAgent: String?, text: String,
        attachmentIds: [String], choices: NewChatChoices
    ) async throws -> String {
        guard agent == .acp else {
            return try await client.createChatWith(
                projectId: projectId, agent: agent, text: text, attachmentIds: attachmentIds, choices: choices
            )
        }

        guard let acpAgent else {
            throw CoreError.Invalid(reason: "pick an agent first")
        }

        return try await client.createAcpChatWith(
            projectId: projectId, acpAgent: acpAgent, text: text, attachmentIds: attachmentIds, choices: choices
        )
    }
}
