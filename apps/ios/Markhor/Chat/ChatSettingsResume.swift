import SwiftUI

struct ChatResumeActions {
    let load: () async throws -> ResumeState
    let setOn: (Bool) async -> String?
    let cancel: (String) async -> String?
}

/* hidden until loaded, so the sheet never shifts */
struct ChatSettingsResume: View {
    let actions: ChatResumeActions
    @State private var state: ResumeState?
    @State private var problem: String?
    @State private var working = false

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Usage limit").font(.r4(15, .medium)).foregroundStyle(Color.r4(\.muted)).padding(.leading, 4)
            VStack(spacing: 0) {
                Toggle("Resume at limit reset", isOn: autoResume)
                    .font(.r4(16))
                    .tint(Color.r4(\.text))
                    .foregroundStyle(Color.r4(\.text))
                    .padding(.horizontal, 14)
                    .frame(minHeight: 52)
                    .disabled(state == nil || working)

                if let task = ChatResumeNote.cancelableTask(state) {
                    RowDivider()
                    cancelButton(task)
                }
            }
            .r4Panel()

            Text(problem ?? ChatResumeNote.text(state) ?? ChatResumeNote.idle)
                .font(.r4(13))
                .foregroundStyle(Color.r4(problem == nil ? \.muted : \.failed))
                .padding(.horizontal, 4)
        }
        .task { await refresh() }
    }

    private var autoResume: Binding<Bool> {
        Binding(
            get: { state?.autoResume ?? false },
            set: { next in run { await actions.setOn(next) } }
        )
    }

    private func cancelButton(_ task: String) -> some View {
        Button {
            run { await actions.cancel(task) }
        } label: {
            Text("Cancel waiting resume")
                .font(.r4(16))
                .foregroundStyle(Color.r4(\.failed))
                .frame(maxWidth: .infinity, minHeight: 52, alignment: .leading)
                .padding(.horizontal, 14)
                .r4TapArea()
        }
        .buttonStyle(.plain)
        .disabled(working)
    }

    private func run(_ work: @escaping () async -> String?) {
        working = true
        Task {
            problem = await work()
            working = false
            await refresh()
        }
    }

    private func refresh() async {
        do {
            state = try await actions.load()
        } catch {
            CoreLog.failed("resume-state", error)
            problem = userMessage(for: error)
        }
    }
}
