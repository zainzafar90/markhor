import Foundation

@MainActor
final class NewChatViewModel: ObservableObject {
    enum Load {
        case loading
        case ready
        case failed(String)
    }

    private let model: AppModel
    private(set) var serverId: String
    @Published private(set) var load = Load.loading
    @Published private(set) var projects: [ProjectOption] = []
    @Published private(set) var agents: [AgentOption] = []
    @Published private(set) var starting = false
    private var gate = NewChatStartGate()
    @Published var projectId: String?
    @Published var agent: AgentKind?
    @Published var text = ""
    @Published var error: String?
    var onCreated: (String) -> Void = { _ in }
    /* screenshot fixtures only: picker, filled, start */
    var fixture: String?

    init(model: AppModel) {
        self.model = model
        serverId = model.firstServerId
    }

    var project: ProjectOption? {
        projects.first { $0.id == projectId }
    }

    var ready: Bool {
        if case .ready = load {
            return true
        }

        return false
    }

    var canStart: Bool {
        guard ready else {
            return false
        }

        return !starting && agent != nil && !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    func start() async {
        do {
            let client = try model.client(for: serverId)

            projects = try await client.projects()
            agents = client.agents()
            agent = agents.first { $0.isDefault }?.agent
            projectId = projects.first?.id
            load = agents.isEmpty ? .failed("The server has not said which agents it offers yet.") : .ready
            followProjectDefault()
            await runFixture()
        } catch {
            CoreLog.failed("new-chat-load", error)
            load = .failed(userMessage(for: error))
        }
    }

    func choose(project id: String?) {
        projectId = id
        followProjectDefault()
    }

    func folders() -> NewChatFolderModel {
        NewChatFolderModel(model: model, serverId: serverId)
    }

    func added(_ project: ProjectOption) {
        projects.removeAll { $0.id == project.id }
        projects.insert(project, at: 0)
        choose(project: project.id)
    }

    func create() async {
        guard canStart, let agent, gate.begin() else {
            return
        }

        starting = true
        error = nil

        do {
            let id = try await BackgroundWork.run("new-chat") {
                try await self.model.client(for: self.serverId).createChat(projectId: self.projectId, agent: agent, text: self.text, attachmentIds: [])
            }

            Haptics.send()
            onCreated(id)
        } catch {
            CoreLog.failed("new-chat-create", error)
            self.error = userMessage(for: error)
            gate.release()
            starting = false
        }
    }

    private func followProjectDefault() {
        guard let wanted = project?.defaultAgent, agents.contains(where: { $0.agent == wanted }) else {
            return
        }

        agent = wanted
    }
}

extension NewChatViewModel {
    func runFixture() async {
        guard fixture == "new-chat-start" || fixture == "new-chat-filled" else {
            return
        }

        text = "Add a dark mode toggle to the settings screen"

        if fixture == "new-chat-start" {
            await create()
        }
    }
}
