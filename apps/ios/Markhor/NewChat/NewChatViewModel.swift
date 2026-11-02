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
    private var ticket: String?
    @Published private(set) var load = Load.loading
    @Published private(set) var groups: [ServerProjects] = []
    @Published private(set) var agents: [AgentOption] = []
    @Published private(set) var starting = false
    private var gate = NewChatStartGate()
    let choices: NewChatChoicesModel
    @Published var projectId: String?
    @Published var agent: AgentKind?
    @Published var text = ""
    @Published var error: String?
    /* why the branch may be old */
    @Published private(set) var baseNote: String?
    private var opened: (server: String, id: String)?
    var onCreated: (_ serverId: String, _ id: String) -> Void = { _, _ in }
    /* screenshot fixtures only: picker, filled, start */
    var fixture: String?

    init(model: AppModel) {
        self.model = model
        choices = NewChatChoicesModel(model: model)
        serverId = model.firstServerId
    }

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

    var canStart: Bool {
        guard ready else {
            return false
        }

        return !starting && agent != nil && !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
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
            await runFixture()
        } catch {
            CoreLog.failed("new-chat-load", error)
            load = .failed(userMessage(for: error))
        }
    }

    /* agents belong to the chosen server */
    private func select(server id: String) throws {
        let next = model.ticket(for: id)
        let client = try model.client(for: id, ticket: next)

        serverId = id
        ticket = next
        agents = client.agents()
        agent = agents.first { $0.isDefault }?.agent
    }

    /* agents arrive with the server's first sync */
    func awaitAgents() async {
        while agents.isEmpty, !Task.isCancelled {
            try? await Task.sleep(for: .seconds(1))
            offerAgents()
        }
    }

    private func offerAgents() {
        guard let found = try? model.client(for: serverId, ticket: ticket).agents(), !found.isEmpty else {
            return
        }

        agents = found
        agent = found.first { $0.isDefault }?.agent
        followProjectDefault()
        followChoices()
    }

    func choose(server id: String, project: String?) {
        do {
            if id != serverId || agents.isEmpty {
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
            let (id, note) = try await BackgroundWork.run("new-chat") { [model, ticket, projectId, text] in
                let client = try model.client(for: server, ticket: ticket)
                let id = try await client
                    .createChatWith(projectId: projectId, agent: agent, text: text, attachmentIds: [], choices: picked)

                return (id, client.takeBaseNote(chatId: id))
            }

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
        followChoices()
    }

    private func followChoices() {
        choices.follow(NewChatScope(serverId: serverId, ticket: ticket, agent: agent, projectId: projectId))
    }

    private func followProjectDefault() {
        guard let wanted = project?.defaultAgent, agents.contains(where: { $0.agent == wanted }) else {
            return
        }

        agent = wanted
    }
}
