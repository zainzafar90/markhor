import SwiftUI

struct DiffGitBar: View {
    @ObservedObject var git: DiffGitModel
    @State private var confirmingPush = false

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            TextField("Commit message", text: $git.message, axis: .vertical)
                .lineLimit(1...4)
                .font(.r4(16))
                .padding(12)
                .overlay(RoundedRectangle(cornerRadius: R4Theme.radii.button).stroke(Color.r4(\.strongLine), lineWidth: 1))
                .disabled(git.busy || git.locked)

            HStack(spacing: 10) {
                Button("Commit all") { Task { await git.commit() } }
                    .buttonStyle(R4ButtonStyle(kind: .primary))
                    .disabled(!git.canCommit)

                Button("Push") { confirmingPush = true }
                    .buttonStyle(R4ButtonStyle(kind: .secondary))
                    .disabled(git.busy || git.locked)
            }

            if let problem = git.problem {
                Text(problem).font(.r4(14)).foregroundStyle(Color.r4(\.failed))
            } else if let notice = git.notice {
                Text(notice).font(.r4(14)).foregroundStyle(Color.r4(\.muted))
            }
        }
        .padding(.vertical, 10)
        .onChange(of: git.locked) { _, locked in
            if locked {
                confirmingPush = false
            }
        }
        .confirmationDialog("Push this branch?", isPresented: $confirmingPush, titleVisibility: .visible) {
            Button("Push") { Task { await git.pushBranch() } }
        } message: {
            Text("This sends the current branch to its remote.")
        }
        .confirmationDialog(
            git.question ?? "",
            isPresented: Binding(get: { git.question != nil }, set: { if !$0 { git.dismissQuestion() } }),
            titleVisibility: .visible
        ) {
            Button("Continue on this branch") { git.choose(.confirmed) }
            Button("Branch off first") { git.choose(.branchOff) }
            Button("Cancel", role: .cancel) { git.dismissQuestion() }
        }
    }
}
