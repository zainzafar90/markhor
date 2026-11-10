import Combine
import Foundation

@MainActor
final class NewChatViewModel: ObservableObject {
    enum Load {
        case loading
        case ready
        case failed(String)
    }

    private let model: AppModel
    @Published private(set) var serverId: String
    private(set) var ticket: String?
    @Published private(set) var load = Load.loading
    @Published private(set) var groups: [ServerProjects] = []
    @Published private(set) var agents: [AgentOption] = []
    @Published private(set) var acpAgents: [AcpAgentOption] = []
    @Published private(set) var starting = false
    private var gate = NewChatStartGate()
    let choices: NewChatChoicesModel
    let files: NewChatFiles
    private var forwarding: AnyCancellable?
    @Published var projectId: String?
    @Published var agent: AgentKind?
    /* set only while the agent is ACP */
    @Published private(set) var acpAgent: String?
    @Published var text = ""
    @Published var error: String?
    /* why the branch may be old */
    @Published private(set) var baseNote: String?
    private var opened: (server: String, id: String)?
    var onCreated: (_ serverId: String, _ id: String) -> Void = { _, _ in }
    /* screenshot fixtures only: picker, filled, start */
    var fixture: String?
    var prefill: NewChatPrefill?

    init(model: AppModel) {
        self.model = model
        choices = NewChatChoicesModel(model: model)
        files = NewChatFiles(model: model)
        serverId = model.firstServerId
        forwarding = files.objectWillChange.sink { [weak self] in self?.objectWillChange.send() }
    }

    func start() async {
        do {
            groups = await model.fleet.projects()

            guard let first = groups.first(where: \.online) else {
                _ = try await model.client(for: serverId).projects()
                load = .failed("No server answered. Try again in a moment.")
                return
            }

            try select(server: first.serverId)
            projectId = first.projects.first?.id
            load = .ready
            followProjectDefault()
            followChoices()
            applyPrefill()
            await runFixture()
        } catch {
            CoreLog.failed("new-chat-load", error)
            load = .failed(userMessage(for: error))
        }
    }

    private func applyPrefill() {
        guard let prefill else {
            return
        }

        text = prefill.prompt

        if let found = prefill.match(in: groups) {
            choose(server: found.server, project: found.project)
        }
    }

    /* agents belong to the chosen server */
    private func select(server id: String) throws {
        let next = model.ticket(for: id)
        let client = try model.client(for: id, ticket: next)

        serverId = id
        ticket = next
        adopt(client.agents(), acp: client.acpAgents())
    }

    /* native default first; an ACP-only server starts on its first */
    private func adopt(_ found: [AgentOption], acp: [AcpAgentOption]) {
        agents = found
        acpAgents = acp
        agent = found.first { $0.isDefault }?.agent
        acpAgent = nil

        if agent == nil, let first = acp.first {
            agent = .acp
            acpAgent = first.id
        }
    }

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

    func choose(server id: String, project: String?) {
        do {
            if id != serverId || (agents.isEmpty && acpAgents.isEmpty) {
                try select(server: id)
            }

            projectId = project
            followProjectDefault()
            followChoices()
        } catch {
            CoreLog.failed("new-chat-server", error)
            self.error = userMessage(for: error)
        }
    }

    func isChosen(server id: String, project: String?) -> Bool {
        serverId == id && projectId == project
    }

    func folders(server id: String) -> NewChatFolderModel {
        NewChatFolderModel(model: model, serverId: id, ticket: model.ticket(for: id))
    }

    func projectCreator(server id: String) -> NewChatProjectModel {
        NewChatProjectModel(model: model, serverId: id, ticket: model.ticket(for: id))
    }

    func added(_ project: ProjectOption, server id: String) {
        groups = groups.map { $0.serverId == id ? $0.adding(project) : $0 }
        choose(server: id, project: project.id)
    }

    func create() async {
        guard canStart, let agent, gate.begin() else {
            return
        }

        starting = true
        error = nil

        let server = serverId
        let picked = choices.record

        do {
            let (id, note) = try await NewChatCreation.run(
                model: model, server: server, ticket: ticket, projectId: projectId,
                agent: agent, acpAgent: acpAgent, text: text, attachmentIds: files.ids, choices: picked
            )

            Haptics.send()
            opened = (server, id)
            baseNote = note

            if note == nil {
                openCreated()
            }
        } catch {
            CoreLog.failed("new-chat-create", error)
            self.error = userMessage(for: error)
            gate.release()
            starting = false
        }
    }

    func openCreated() {
        baseNote = nil

        if let opened {
            onCreated(opened.server, opened.id)
        }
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

    private func followChoices() {
        choices.follow(NewChatScope(serverId: serverId, ticket: ticket, agent: agent, acpAgent: acpAgent, projectId: projectId))
    }

    private func followProjectDefault() {
        guard let wanted = project?.defaultAgent, agents.contains(where: { $0.agent == wanted }) else {
            return
        }

        agent = wanted
        acpAgent = nil
    }
}
