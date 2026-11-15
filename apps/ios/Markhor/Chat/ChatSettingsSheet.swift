import SwiftUI

struct ChatSettingsSheet: View {
    @ObservedObject var draft: ChatSettingsDraft
    let load: (AgentPick) async throws -> ModelsView
    let saved: (AgentPick) -> ModelsView?
    let pending: () async throws -> PendingSwitchView?
    let save: (SettingsChange) async -> (view: ChatSettingsView?, problem: String?)
    let saveOptions: (OptionsChange) async -> String?
    let switchAgent: (AgentPick, String?) async -> String?
    let resume: ChatResumeActions?
    let projectTools: ChatProjectToolsActions?
    let close: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            ScrollView {
                VStack(alignment: .leading, spacing: 22) {
                    if draft.showsAgents {
                        ChatSettingsAgents(draft: draft)
                    }
                    ChatSettingsModels(draft: draft)
                    ChatSettingsOptions(draft: draft)
                    if let projectTools {
                        ChatSettingsProjectTools(actions: projectTools)
                    }
                    if let resume {
                        ChatSettingsResume(actions: resume)
                    }
                    if let problem = draft.problem {
                        Text(problem).font(.r4(13)).foregroundStyle(Color.r4(\.failed))
                    }
                }
                .padding(.horizontal, 16)
                .padding(.bottom, 24)
            }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .task(id: draft.choice) { await loadModels() }
        .task { await loadPending() }
    }

    private var header: some View {
        HStack {
            pill("Cancel", action: close)
            Spacer()
            Text("Chat settings").font(.r4(17, .semibold)).foregroundStyle(Color.r4(\.text))
            Spacer()
            pill(draft.saving ? "Saving" : "Done", action: done).disabled(draft.saving)
        }
        .padding(.horizontal, 16)
        .padding(.top, 14)
        .padding(.bottom, 12)
    }

    private func pill(_ title: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title)
                .font(.r4(15, .medium))
                .foregroundStyle(Color.r4(\.text))
                .padding(.horizontal, 14)
                .frame(minHeight: 36)
                .background(Color.r4(\.raised), in: Capsule())
                .r4TapArea()
        }
        .buttonStyle(.plain)
    }

    private func done() {
        let options = draft.optionsChange

        switch draft.action {
        case .none:
            guard let options else {
                return close()
            }

            finish { await saveOptions(options) }
        case .change(let change):
            finish { await saveChange(change, then: options) }
        case .switchAgent(let agent, let model): finish { await switchAgent(agent, model) }
        }
    }

    private func saveChange(_ change: SettingsChange, then options: OptionsChange?) async -> String? {
        let saved = await save(change)

        if let problem = saved.problem {
            return problem
        }

        if let view = saved.view {
            draft.rebase(on: view)
        }

        guard let options else {
            return nil
        }

        return await saveOptions(options)
    }

    private func finish(_ work: @escaping () async -> String?) {
        draft.saving = true
        Task {
            let problem = await work()

            draft.saving = false
            draft.problem = problem

            if problem == nil {
                close()
            }
        }
    }

    private func loadModels() async {
        guard draft.models == nil else {
            return
        }

        let agent = draft.choice

        draft.models = saved(agent)
        draft.modelsNote = nil

        do {
            let found = try await load(agent)

            if draft.choice == agent, !found.models.isEmpty || draft.models == nil {
                draft.models = found
            }
        } catch {
            CoreLog.failed("chat-settings-models", error)

            if draft.models == nil {
                draft.modelsNote = "Models unavailable: \(userMessage(for: error))"
            }
        }
    }

    /* no undo row is not worth an error */
    private func loadPending() async {
        do {
            draft.pending = try await pending()
        } catch {
            CoreLog.failed("chat-settings-pending", error)
        }
    }
}
