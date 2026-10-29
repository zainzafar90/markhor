import UIKit

extension ChatViewController {
    func showSetting(_ setting: ComposerSetting) {
        let state = ComposerOptionModel()
        let title = Self.title(setting)

        SheetPresenter.present(
            ComposerOptionSheet(title: title, state: state, pick: { [weak self] in self?.choose(setting, $0, state) }, close: { [weak self] in self?.dismissTop() }),
            from: self, detents: [.medium(), .large()]
        )
        Task { @MainActor in await load(setting, state) }
    }

    private static func title(_ setting: ComposerSetting) -> String {
        switch setting {
        case .model: "Model"
        case .effort: "Effort"
        case .permission: "Permission"
        case .plan: "Plan mode"
        }
    }

    private func load(_ setting: ComposerSetting, _ state: ComposerOptionModel) async {
        let current = viewModel.settings

        switch setting {
        case .permission:
            state.fill(current.permissionOptions.map {
                ComposerOption(id: "\($0.kind)", title: $0.label, detail: $0.detail, selected: $0.kind == current.permission)
            })
        case .plan:
            state.fill([
                ComposerOption(id: "on", title: "On", detail: "Plan first, then ask before changing anything.", selected: current.plan),
                ComposerOption(id: "off", title: "Off", selected: !current.plan),
            ])
        case .model, .effort:
            await loadModels(setting, state, current)
        }
    }

    private func loadModels(_ setting: ComposerSetting, _ state: ComposerOptionModel, _ current: ChatSettingsView) async {
        do {
            let view = try await viewModel.core.models(current.agent)

            if setting == .model {
                state.fill(view.models.map {
                    ComposerOption(id: $0.id, title: $0.label, detail: $0.isDefault ? "Default" : "", selected: $0.id == current.model)
                }, problem: view.problem)
                return
            }

            let efforts = view.models.first { $0.id == current.model }?.efforts ?? []

            state.fill(efforts.map { ComposerOption(id: $0, title: $0.capitalized, selected: $0 == current.effort) },
                       problem: efforts.isEmpty ? "This agent does not list effort levels." : view.problem)
        } catch {
            CoreLog.failed("models", error)
            state.fill([], problem: userMessage(for: error))
        }
    }

    private func choose(_ setting: ComposerSetting, _ id: String, _ state: ComposerOptionModel) {
        var change = SettingsChange(model: nil, effort: nil, permission: nil, plan: nil)

        switch setting {
        case .model: change.model = id
        case .effort: change.effort = id
        case .plan: change.plan = id == "on"
        case .permission:
            guard let kind = viewModel.settings.permissionOptions.first(where: { "\($0.kind)" == id })?.kind else {
                return
            }

            change.permission = kind
        }

        Haptics.tick()
        state.saving = id
        Task { @MainActor in
            let problem = await model.perform("apply-settings") { [core = viewModel.core] in _ = try await core.apply(change) }

            state.saving = nil

            if let problem {
                state.problem = problem
            } else {
                dismissTop()
            }
        }
    }
}
