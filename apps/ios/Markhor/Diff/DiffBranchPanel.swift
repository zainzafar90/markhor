import SwiftUI

struct DiffBranchPanel: View {
    @ObservedObject var branch: DiffBranchModel
    let viewBranch: String?

    private var current: String? {
        DiffBranchRules.shown(fetched: branch.current, view: viewBranch)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Button { Task { await branch.toggle() } } label: {
                HStack(spacing: 6) {
                    Image.lucide(.gitBranch).resizable().frame(width: 14, height: 14)
                    Text(current ?? "Detached").font(.r4(14, .medium)).lineLimit(1)
                    Image.lucide(.chevronDown).resizable().frame(width: 12, height: 12)
                }
                .foregroundStyle(Color.r4(\.text))
                .frame(minHeight: 44)
            }
            .disabled(branch.busy)
            .accessibilityLabel("Branch")
            .accessibilityValue(current ?? "Detached")
            .accessibilityHint("Shows branches to switch to")

            if branch.isOpen {
                choices
            }

            if branch.busy {
                Text("Working…").font(.r4(14)).foregroundStyle(Color.r4(\.muted))
            } else if let problem = branch.problem {
                Text(problem).font(.r4(14)).foregroundStyle(Color.r4(\.failed))
            } else if let notice = branch.notice {
                Text(notice).font(.r4(14)).foregroundStyle(Color.r4(\.muted))
            }
        }
        .padding(.vertical, 4)
        .onChange(of: viewBranch) { _, _ in branch.invalidate() }
    }

    @ViewBuilder
    private var choices: some View {
        if branch.capped {
            Text("Showing the newest branches. Search to find others.")
                .font(.r4(14)).foregroundStyle(Color.r4(\.muted))

            TextField("Search branches…", text: $branch.search)
                .font(.r4(16))
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .submitLabel(.search)
                .onSubmit { Task { await branch.submitSearch() } }
                .padding(12)
                .overlay(RoundedRectangle(cornerRadius: R4Theme.radii.button).stroke(Color.r4(\.strongLine), lineWidth: 1))
                .disabled(branch.busy)
                .accessibilityLabel("Search branches")
        }

        ForEach(branch.names, id: \.self) { name in
            Button(name == current ? "\(name) (current)" : name) {
                Task { await branch.run(.switchTo(name)) }
            }
            .buttonStyle(R4ButtonStyle(kind: .secondary))
            .disabled(branch.busy || name == current)
            .accessibilityLabel("Switch to \(name)")
        }

        TextField("New branch…", text: $branch.newName)
            .font(.r4(16))
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .padding(12)
            .overlay(RoundedRectangle(cornerRadius: R4Theme.radii.button).stroke(Color.r4(\.strongLine), lineWidth: 1))
            .disabled(branch.busy)
            .accessibilityLabel("New branch name")

        Button("Create branch") {
            Task { await branch.run(.create(branch.newName.trimmingCharacters(in: .whitespacesAndNewlines))) }
        }
        .buttonStyle(R4ButtonStyle(kind: .primary))
        .disabled(!DiffBranchRules.canCreate(branch.newName, busy: branch.busy))
    }
}
