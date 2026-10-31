import SwiftUI

struct ChatSettingsSheet: View {
    @ObservedObject var draft: ChatSettingsDraft
    let load: () async throws -> ModelsView
    let save: (SettingsChange) async -> String?
    let close: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            ScrollView {
                VStack(alignment: .leading, spacing: 22) {
                    ChatSettingsModels(draft: draft)
                    ChatSettingsOptions(draft: draft)
                    if let problem = draft.problem {
                        Text(problem).font(.r4(13)).foregroundStyle(Color.r4(\.failed))
                    }
                }
                .padding(.horizontal, 16)
                .padding(.bottom, 24)
            }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .task { await loadModels() }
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
        guard let change = draft.change else {
            close()
            return
        }

        draft.saving = true
        Task {
            let problem = await save(change)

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

        do {
            draft.models = try await load()
        } catch {
            CoreLog.failed("chat-settings-models", error)
            draft.problem = userMessage(for: error)
        }
    }
}
