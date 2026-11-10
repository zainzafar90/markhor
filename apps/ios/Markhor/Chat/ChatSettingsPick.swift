import Foundation

/* acp is the agent id of an ACP pick */
struct AgentPick: Hashable {
    let agent: AgentKind
    let acp: String?
    let label: String

    init(agent: AgentKind, acp: String? = nil, label: String? = nil) {
        self.agent = agent
        self.acp = acp
        self.label = label ?? agent.displayName
    }

    init(_ settings: ChatSettingsView) {
        self.init(agent: settings.agent, acp: settings.acpAgent)
    }

    init(_ pending: PendingSwitchView) {
        self.init(agent: pending.agent, acp: pending.acpAgent)
    }

    /* the label never decides which agent it is */
    static func == (left: AgentPick, right: AgentPick) -> Bool {
        left.agent == right.agent && left.acp == right.acp
    }

    func hash(into hasher: inout Hasher) {
        hasher.combine(agent)
        hasher.combine(acp)
    }

    /* built-in agents first, then the installed ACP ones */
    static func rows(agents: [AgentKind], acp: [AcpAgentOption], current: ChatSettingsView) -> [AgentPick] {
        let builtIn = agents.filter { $0 != .acp }.map { AgentPick(agent: $0) }
        let installed = acp.map { AgentPick(agent: .acp, acp: $0.id, label: $0.label) }
        let own = current.agent == .acp ? AgentPick(current) : nil

        /* an acp chat lists itself so it can leave */
        guard let own, !installed.contains(own) else {
            return builtIn + installed
        }

        return [AgentPick(agent: .acp, acp: own.acp, label: own.acp ?? own.label)] + builtIn + installed
    }
}
