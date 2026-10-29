import SwiftUI

/* edits stay local until Done; Cancel throws them away */
@MainActor
final class ChatSettingsDraft: ObservableObject {
    let initial: ChatSettingsView
    @Published var models: ModelsView?
    @Published var model: String
    @Published var effort: String
    @Published var permission: PermissionKind
    @Published var plan: Bool
    @Published var query = ""
    @Published var saving = false
    @Published var problem: String?

    init(settings: ChatSettingsView, models: ModelsView?) {
        initial = settings
        self.models = models
        model = settings.model
        effort = settings.effort
        permission = settings.permission
        plan = settings.plan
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
        ComposerLabels.isPlaceholder(effort) ? "Default" : effort.capitalized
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

    func title(_ option: ModelOption) -> String {
        ComposerLabels.isPlaceholder(option.label) ? initial.agent.displayName : option.label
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
