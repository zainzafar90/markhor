import SwiftUI

struct PullRequestActionsView: View {
    @ObservedObject var model: PullRequestActionsModel
    let head: String
    let onDone: () async -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if model.step == .writing {
                TextField("Comment", text: $model.text, axis: .vertical)
                    .font(.r4(15))
                    .textInputAutocapitalization(.sentences)
                    .padding(12)
                    .r4Panel()
                    .accessibilityLabel("Comment text")
                    .disabled(model.busy)
            }

            if model.step == .confirming {
                Text("Approve this pull request?").font(.r4(15, .medium)).foregroundStyle(Color.r4(\.text))
            }

            if let error = model.error {
                Text(error).font(.r4(13)).foregroundStyle(Color.r4(\.failed))
            }

            HStack(spacing: 10) { buttons }.disabled(model.busy)
        }
        .padding(.vertical, 8)
    }

    @ViewBuilder
    private var buttons: some View {
        switch model.step {
        case .idle:
            action("Comment", .secondary, "Write a comment") { model.start(.writing) }
            action("Approve", .secondary, "Approve this pull request") { model.start(.confirming) }
        case .writing:
            action("Cancel", .secondary, "Cancel the comment") { model.cancel() }
            action("Send", .primary, "Send the comment") { await finish { await model.send(head: head) } }
        case .confirming:
            action("Cancel", .secondary, "Cancel the approval") { model.cancel() }
            action("Approve", .primary, "Confirm approval") { await finish { await model.approve(head: head) } }
        }
    }

    private func action(_ title: String, _ kind: R4ButtonStyle.Kind, _ label: String, run: @escaping () async -> Void) -> some View {
        Button(title) { Task { await run() } }
            .buttonStyle(R4ButtonStyle(kind: kind))
            .accessibilityLabel(label)
    }

    private func finish(_ write: () async -> Bool) async {
        if await write() {
            await onDone()
        }
    }
}
