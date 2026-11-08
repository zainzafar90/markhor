import SwiftUI

struct NewChatBranchMenu: View {
    @ObservedObject var choices: NewChatChoicesModel

    var body: some View {
        if NewChatChoiceRules.offersBranches(choices.branches) {
            Menu {
                Section("Others start a new worktree") {
                    ForEach(NewChatChoiceRules.menuBranches(choices.branches?.branches ?? []), id: \.name) { option in
                        Button {
                            Haptics.tick()
                            choices.pick(branch: option)
                        } label: {
                            if choices.isPicked(branch: option) {
                                Label(option.name, systemImage: "checkmark")
                            } else {
                                Text(option.name)
                            }
                        }
                    }
                }
            } label: {
                HStack(spacing: 6) {
                    Image.lucide(.gitBranch).resizable().frame(width: 14, height: 14)
                    Text(choices.branchTitle).font(.r4(14, .medium)).lineLimit(1)
                    Image.lucide(.chevronDown).resizable().frame(width: 12, height: 12)
                }
                .foregroundStyle(Color.r4(\.text))
                .frame(minHeight: 44)
            }
            .accessibilityLabel("Branch")
            .accessibilityValue(choices.branchTitle)
            .accessibilityIdentifier("new-chat-branch")
        }
    }
}
