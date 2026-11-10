import SwiftUI

/* edits a message that is still waiting in the queue */
struct QueueEditSheet: View {
    @State var text: String
    let save: (String) async -> String?
    let close: () -> Void

    @State private var problem: String?
    @State private var saving = false

    private var canSave: Bool {
        !saving && !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Edit message").font(.r4(17, .semibold)).foregroundStyle(Color.r4(\.text))
                Spacer()
                R4HeaderButton(title: "Cancel", action: close)
                R4HeaderButton(title: "Save") {
                    saving = true
                    Task { @MainActor in
                        problem = await save(text)
                        saving = false
                    }
                }
                    .disabled(!canSave)
            }
            .padding(.top, 12)
            TextEditor(text: $text)
                .font(.r4(16))
                .scrollContentBackground(.hidden)
                .padding(10)
                .r4Panel()
                .accessibilityLabel("Queued message")
            if let problem {
                Text(problem).font(.r4(13)).foregroundStyle(Color.r4(\.failed))
            }
        }
        .padding(.horizontal, 16)
        .background(Color.r4(\.ground).ignoresSafeArea())
    }
}
