import Foundation

/* agent choice follows the server and project */
extension NewChatViewModel {
    /* agents arrive with the server's first sync */
    func awaitAgents() async {
        while agents.isEmpty, acpAgents.isEmpty, !Task.isCancelled {
            try? await Task.sleep(for: .seconds(1))
            offerAgents()
        }
    }

    private func offerAgents() {
        guard let client = try? model.client(for: serverId, ticket: ticket) else {
            return
        }

        let found = client.agents()
        let acp = client.acpAgents()

        guard !found.isEmpty || !acp.isEmpty else {
            return
        }

        adopt(found, acp: acp)
        followProjectDefault()
        followChoices()
    }

    func choose(agent next: AgentKind) {
        agent = next
        acpAgent = nil
        followChoices()
    }

    func choose(acp id: String) {
        agent = .acp
        acpAgent = id
        followChoices()
    }

    func followChoices() {
        choices.follow(NewChatScope(serverId: serverId, ticket: ticket, agent: agent, acpAgent: acpAgent, projectId: projectId))
    }

    func followProjectDefault() {
        guard let wanted = project?.defaultAgent, agents.contains(where: { $0.agent == wanted }) else {
            return
        }

        agent = wanted
        acpAgent = nil
    }
}
