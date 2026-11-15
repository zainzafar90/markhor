import UIKit

extension ChatViewController {
    func showSettings() {
        let client = try? model.client(for: viewModel.serverId)
        let busy = viewModel.composer.running || viewModel.status == .needsYou
        let draft = ChatSettingsDraft(
            settings: viewModel.settings,
            models: viewModel.models,
            agents: client?.agents().map(\.agent) ?? [],
            acp: client?.acpAgents() ?? [],
            blockReason: ChatSettingsDraft.reason(offline: viewModel.composer.offline, busy: busy),
            toggles: { [core = viewModel.core] agent, picked in core.optionToggles(agent, picked) }
        )
        let sheet = ChatSettingsSheet(
            draft: draft,
            load: { [core = viewModel.core] pick in
                guard let id = pick.acp else {
                    return try await core.models(pick.agent)
                }

                guard let client else {
                    throw CoreError.Invalid(reason: "This server is offline.")
                }

                return try await client.newChatAcpModels(acpAgent: id)
            },
            saved: { pick in pick.acp == nil ? client?.savedNewChatModels(agent: pick.agent) : nil },
            pending: { [core = viewModel.core] in try await core.pendingSwitch() },
            save: { [weak self] change in
                guard let self else {
                    return (nil, nil)
                }

                var view: ChatSettingsView?
                let problem = await model.perform("apply-settings") { [core = viewModel.core] in view = try await core.apply(change) }

                return (view, problem)
            },
            saveOptions: { [weak self] change in
                guard let self else {
                    return nil
                }

                return await model.perform("apply-agent-options") { [core = viewModel.core] in _ = try await core.applyOptions(change) }
            },
            switchAgent: { [weak self] pick, picked in await self?.switchAgent(pick, model: picked) },
            resume: client.map(resumeActions),
            projectTools: client.map(projectToolsActions),
            close: { [weak self] in self?.dismissTop() }
        )

        SheetPresenter.present(sheet, from: self, detents: [.large()])
    }

    private func resumeActions(_ client: MarkhorClient) -> ChatResumeActions {
        let chat = viewModel.conversationId
        let ticket = model.ticket(for: viewModel.serverId)

        return ChatResumeActions(
            load: { try await client.resumeState(conversationId: chat, ticket: ticket) },
            setOn: { [model] on in
                await model.perform("auto-resume") { try await client.setAutoResume(conversationId: chat, on: on, ticket: ticket) }
            },
            cancel: { [model] task in
                await model.perform("cancel-resume") { try await client.cancelResume(taskId: task, ticket: ticket) }
            }
        )
    }

    private func projectToolsActions(_ client: MarkhorClient) -> ChatProjectToolsActions {
        let chat = viewModel.conversationId
        let ticket = model.ticket(for: viewModel.serverId)

        return ChatProjectToolsActions(
            load: { try await client.ownMcp(conversationId: chat, ticket: ticket) },
            set: { [model] on in
                await model.perform("own-mcp") { _ = try await client.setOwnMcp(conversationId: chat, on: on, ticket: ticket) }
            }
        )
    }

    private func switchAgent(_ pick: AgentPick, model picked: String?) async -> String? {
        var note: String?
        let problem = await model.perform("switch-agent") { [core = viewModel.core] in
            note = try await core.switchAgent(pick, model: picked).modeNote
        }

        if let note {
            viewModel.onProblem(note)
        }

        return problem
    }
}
