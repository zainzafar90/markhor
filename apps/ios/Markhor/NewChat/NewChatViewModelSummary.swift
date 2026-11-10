import Foundation

extension NewChatViewModel {
    var several: Bool {
        groups.count > 1
    }

    var project: ProjectOption? {
        group?.projects.first { $0.id == projectId }
    }

    private var group: ServerProjects? {
        groups.first { $0.serverId == serverId }
    }

    var chipTitle: String {
        let name = project?.name ?? "No project"

        return several ? "\(name) · \(group?.name ?? "")" : name
    }

    var ready: Bool {
        if case .ready = load { true } else { false }
    }

    /* what the agent pill shows */
    var agentTitle: String {
        guard agent == .acp else {
            return agent?.displayName ?? ""
        }

        return acpAgents.first { $0.id == acpAgent }?.label ?? "ACP agent"
    }

    var canStart: Bool {
        guard ready else {
            return false
        }

        return !starting && agent != nil && (agent != .acp || acpAgent != nil) && files.uploading == 0
            && (!text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || !files.staged.isEmpty)
    }

    /* nil until the agent is chosen */
    var fileScope: NewChatFileScope? {
        guard let agent, ready else {
            return nil
        }

        return NewChatFileScope(server: serverId, ticket: ticket, projectId: projectId, agent: agent, acpAgent: acpAgent, choices: choices.record)
    }

    func attachFiles() {
        files.present(scope: { [weak self] in self?.fileScope }, onProblem: { [weak self] in self?.error = $0 })
    }

    func unstageFile(_ id: String) {
        files.unstage(id) { [weak self] in self?.error = $0 }
    }
}
