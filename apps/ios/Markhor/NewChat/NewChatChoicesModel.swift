import Foundation

/* where the two lists come from; a change drops what no longer applies */
struct NewChatScope: Equatable {
    var serverId: String
    var ticket: String?
    var agent: AgentKind?
    var projectId: String?

    func keepsModels(in next: NewChatScope) -> Bool {
        serverId == next.serverId && ticket == next.ticket && agent == next.agent
    }

    func keepsBranches(in next: NewChatScope) -> Bool {
        serverId == next.serverId && ticket == next.ticket && projectId == next.projectId
    }
}

@MainActor
final class NewChatChoicesModel: ObservableObject {
    private let model: AppModel
    private var scope: NewChatScope?
    private var modelTask: Task<Void, Never>?
    private var branchTask: Task<Void, Never>?
    @Published private(set) var models: [ModelOption] = []
    @Published private(set) var branches: BranchList?
    /* nil keeps the server's own choice */
    @Published private(set) var modelId: String?
    @Published private(set) var branch: String?

    init(model: AppModel) {
        self.model = model
    }

    deinit {
        modelTask?.cancel()
        branchTask?.cancel()
    }

    var record: NewChatChoices {
        NewChatChoices(model: modelId, baseBranch: branch)
    }

    var modelTitle: String {
        NewChatChoiceRules.modelTitle(models, picked: modelId)
    }

    var branchTitle: String {
        branch ?? branches?.current ?? "Detached"
    }

    var shownBranches: [BranchOption] {
        NewChatChoiceRules.shown(branches)
    }

    func isPicked(model option: ModelOption) -> Bool {
        NewChatChoiceRules.isPicked(option, picked: modelId)
    }

    func isPicked(branch option: BranchOption) -> Bool {
        option.name == (branch ?? branches?.current)
    }

    func pick(model option: ModelOption) {
        modelId = option.isDefault ? nil : option.id
    }

    func pick(branch option: BranchOption) {
        branch = option.name == branches?.current ? nil : option.name
    }

    func follow(_ next: NewChatScope) {
        let old = scope

        scope = next

        if old?.keepsModels(in: next) != true {
            reloadModels(next)
        }

        if old?.keepsBranches(in: next) != true {
            reloadBranches(next)
        }
    }

    private func reloadModels(_ next: NewChatScope) {
        modelTask?.cancel()
        models = []
        modelId = nil

        guard let agent = next.agent else {
            return
        }

        modelTask = Task { [weak self] in
            let found = await self?.fetchModels(next, agent: agent)

            guard !Task.isCancelled, let self, self.scope == next, let found else {
                return
            }

            self.models = found
        }
    }

    private func reloadBranches(_ next: NewChatScope) {
        branchTask?.cancel()
        branches = nil
        branch = nil

        guard let project = next.projectId else {
            return
        }

        branchTask = Task { [weak self] in
            let found = await self?.fetchBranches(next, project: project)

            guard !Task.isCancelled, let self, self.scope == next, let found else {
                return
            }

            self.branches = found
        }
    }

    /* a failed list only leaves its menu out */
    private func fetchModels(_ next: NewChatScope, agent: AgentKind) async -> [ModelOption]? {
        do {
            let client = try model.client(for: next.serverId, ticket: next.ticket)

            return try await client.newChatModels(agent: agent).models
        } catch {
            CoreLog.failed("new-chat-models", error)
            return nil
        }
    }

    private func fetchBranches(_ next: NewChatScope, project: String) async -> BranchList? {
        do {
            let client = try model.client(for: next.serverId, ticket: next.ticket)

            return try await client.newChatBranches(projectId: project)
        } catch {
            CoreLog.failed("new-chat-branches", error)
            return nil
        }
    }
}
