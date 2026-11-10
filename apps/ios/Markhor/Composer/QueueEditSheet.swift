import SwiftUI

/* edits a message that is still waiting in the queue */
struct QueueEditSheet: View {
    @State var text: String
    let save: (String) -> Void
    let close: () -> Void

    private var canSave: Bool {
        !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Edit message").font(.r4(17, .semibold)).foregroundStyle(Color.r4(\.text))
                Spacer()
                R4HeaderButton(title: "Cancel", action: close)
                R4HeaderButton(title: "Save") { save(text) }
                    .disabled(!canSave)
            }
            .padding(.top, 12)
            TextEditor(text: $text)
                .font(.r4(16))
                .scrollContentBackground(.hidden)
                .padding(10)
                .r4Panel()
                .accessibilityLabel("Queued message")
        }
        .padding(.horizontal, 16)
        .background(Color.r4(\.ground).ignoresSafeArea())
    }
}
