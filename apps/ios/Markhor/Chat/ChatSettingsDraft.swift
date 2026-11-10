import SwiftUI

enum ChatSettingsAction: Equatable {
    case none
    case change(SettingsChange)
    case switchAgent(AgentPick, model: String?)
}

/* edits stay local until Done */
@MainActor
final class ChatSettingsDraft: ObservableObject {
    private(set) var initial: ChatSettingsView
    @Published var models: ModelsView?
    @Published var model: String
    @Published var effort: String
    @Published var permission: PermissionKind
    @Published var plan: Bool
    @Published private var picked: [OptionField: Bool] = [:]
    @Published var query = ""
    @Published var saving = false
    @Published var problem: String?
    @Published var modelsNote: String?
    @Published private(set) var choice: AgentPick
    @Published var pending: PendingSwitchView?
    let picks: [AgentPick]
    let blockReason: String?
    private let rules: (AgentKind, String) -> [OptionToggle]
    private var known: [AgentPick: ModelsView] = [:]

    static let waitForTurn = "Wait for the turn to end, or Stop it"

    static func reason(offline: Bool, busy: Bool) -> String? {
        if offline {
            return "This server is offline."
        }

        return busy ? waitForTurn : nil
    }

    init(settings: ChatSettingsView, models: ModelsView?, agents: [AgentKind], acp: [AcpAgentOption] = [], blockReason: String?, toggles: @escaping (AgentKind, String) -> [OptionToggle] = { _, _ in [] }) {
        rules = toggles
        initial = settings
        self.models = models
        picks = AgentPick.rows(agents: agents, acp: acp, current: settings)
        self.blockReason = blockReason
        choice = AgentPick(settings)
        model = settings.model
        effort = settings.effort
        permission = settings.permission
        plan = settings.plan
    }

    /* a retry compares against what the server holds */
    func rebase(on settings: ChatSettingsView) {
        objectWillChange.send()
        initial = settings
    }

    var agents: [AgentKind] { picks.map(\.agent) }
    var pickedAgent: AgentKind { choice.agent }

    var showsAgents: Bool {
        picks.count > 1
    }

    var isSwitching: Bool {
        choice != AgentPick(initial)
    }

    func isUndo(_ pick: AgentPick) -> Bool {
        pending.map(AgentPick.init) == pick && pick != choice
    }

    func pick(agent: AgentKind) {
        pick(AgentPick(agent: agent))
    }

    /* nothing moves until Done */
    func pick(_ next: AgentPick) {
        guard next != choice, blockReason == nil else {
            return
        }

        known[choice] = models
        choice = next
        models = known[next]
        query = ""
        model = startingModel(for: next)
    }

    /* effort belongs to the chat's current agent */
    func pick(model option: ModelOption) {
        model = option.id

        guard !isSwitching, !option.efforts.isEmpty, !option.efforts.contains(effort), !ComposerLabels.isPlaceholder(effort) else {
            return
        }

        effort = option.efforts.first ?? effort
    }

    private func startingModel(for pick: AgentPick) -> String {
        if pick == AgentPick(initial) {
            return initial.model
        }

        guard let pending, AgentPick(pending) == pick else {
            return "default"
        }

        return pending.model
    }

    var action: ChatSettingsAction {
        if isSwitching {
            return .switchAgent(choice, model: ComposerLabels.isPlaceholder(model) ? nil : model)
        }

        return change.map(ChatSettingsAction.change) ?? .none
    }

    var options: [ModelOption] {
        models?.models ?? []
    }

    var showsSearch: Bool {
        options.count > 8
    }

    var visibleModels: [ModelOption] {
        let text = query.trimmingCharacters(in: .whitespaces).lowercased()

        return text.isEmpty ? options : options.filter { $0.label.lowercased().contains(text) }
    }

    var efforts: [String] {
        options.first { isSelected($0) }?.efforts ?? []
    }

    var effortLabel: String {
        guard ComposerLabels.isPlaceholder(effort) else {
            return effort.capitalized
        }

        return options.first { isSelected($0) }?.defaultEffort?.capitalized ?? "Default"
    }

    var permissionLabel: String {
        initial.permissionOptions.first { $0.kind == permission }?.label ?? "Ask first"
    }

    func isSelected(_ option: ModelOption) -> Bool {
        if option.id == model {
            return true
        }

        return ComposerLabels.isPlaceholder(model) && option.isDefault && !options.contains { $0.id == model }
    }

    var change: SettingsChange? {
        let next = SettingsChange(
            model: model == initial.model ? nil : model,
            effort: effort == initial.effort ? nil : effort,
            permission: permission == initial.permission ? nil : permission,
            plan: plan == initial.plan ? nil : plan
        )

        return next == SettingsChange(model: nil, effort: nil, permission: nil, plan: nil) ? nil : next
    }
}

/* shown only when the draft model supports them */
extension ChatSettingsDraft {
    var toggles: [OptionToggle] {
        guard !isSwitching else {
            return []
        }

        return rules(pickedAgent, model).map { OptionToggle(field: $0.field, label: $0.label, on: picked[$0.field] ?? $0.on) }
    }

    func flip(_ toggle: OptionToggle) {
        picked[toggle.field] = !toggle.on
    }

    var optionsChange: OptionsChange? {
        let changed = Dictionary(uniqueKeysWithValues: toggles.filter { picked[$0.field] != nil && $0.on != savedOn($0.field) }.map { ($0.field, $0.on) })

        guard !changed.isEmpty else {
            return nil
        }

        return OptionsChange(fastMode: changed[.fastMode], thinking: changed[.thinking])
    }

    /* unset: fast off, thinking on */
    private func savedOn(_ field: OptionField) -> Bool {
        field == .fastMode ? initial.fastMode == true : initial.thinking != false
    }
}
