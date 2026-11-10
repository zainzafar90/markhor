import SwiftUI

struct ChatSettingsAgents: View {
    @ObservedObject var draft: ChatSettingsDraft

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Agent").font(.r4(15, .medium)).foregroundStyle(Color.r4(\.muted)).padding(.leading, 4)
            VStack(spacing: 0) {
                ForEach(draft.picks, id: \.self) { agent in
                    row(agent)
                    if agent != draft.picks.last {
                        RowDivider()
                    }
                }
            }
            .r4Panel()
            if let reason = draft.blockReason {
                Text(reason).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).padding(.leading, 4)
            }
        }
    }

    private func row(_ pick: AgentPick) -> some View {
        Button {
            Haptics.tick()
            draft.pick(pick)
        } label: {
            HStack(spacing: 10) {
                AgentMark(agent: pick.agent, size: 18, tint: pick.agent.keepsOwnColor ? Color.r4(\.accent) : Color.r4(\.muted))
                Text(pick.label).font(.r4(16)).foregroundStyle(Color.r4(\.text))
                if draft.isUndo(pick) {
                    Text("Undo the switch").font(.r4(13)).foregroundStyle(Color.r4(\.muted))
                }
                Spacer()
                if draft.choice == pick {
                    Image.lucide(.check).resizable().frame(width: 16, height: 16).foregroundStyle(Color.r4(\.text))
                }
            }
            .padding(.horizontal, 14)
            .frame(minHeight: 52)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(draft.blockReason != nil)
        .opacity(draft.blockReason == nil || draft.choice == pick ? 1 : 0.5)
        .accessibilityAddTraits(draft.choice == pick ? .isSelected : [])
        .accessibilityIdentifier("chat-settings-agent-\(pick.label)")
    }
}
