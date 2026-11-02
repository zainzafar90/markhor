import UIKit

extension ChatViewController {
    func showSettings() {
        let client = try? model.client(for: viewModel.serverId)
        let busy = viewModel.composer.running || viewModel.status == .needsYou
        let draft = ChatSettingsDraft(
            settings: viewModel.settings,
            models: viewModel.models,
            agents: client?.agents().map(\.agent) ?? [],
            blockReason: ChatSettingsDraft.reason(offline: viewModel.composer.offline, busy: busy)
        )
        let sheet = ChatSettingsSheet(
            draft: draft,
            load: { [core = viewModel.core] agent in try await core.models(agent) },
            saved: { agent in client?.savedNewChatModels(agent: agent) },
            pending: { [core = viewModel.core] in try await core.pendingSwitch() },
            save: { [weak self] change in
                guard let self else {
                    return nil
                }

                return await model.perform("apply-settings") { [core = viewModel.core] in _ = try await core.apply(change) }
            },
            switchAgent: { [weak self] agent, picked in await self?.switchAgent(agent, model: picked) },
            close: { [weak self] in self?.dismissTop() }
        )

        SheetPresenter.present(sheet, from: self, detents: [.large()])
    }

    private func switchAgent(_ agent: AgentKind, model picked: String?) async -> String? {
        var note: String?
        let problem = await model.perform("switch-agent") { [core = viewModel.core] in
            note = try await core.switchAgent(agent, model: picked).modeNote
        }

        if let note {
            viewModel.onProblem(note)
        }

        return problem
    }
}
