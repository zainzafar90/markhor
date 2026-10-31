import SwiftUI

struct NewChatAgentChips: View {
    let agents: [AgentOption]
    @Binding var selected: AgentKind?

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(agents, id: \.agent) { option in
                    chip(option.agent)
                }
            }
        }
    }

    private func chip(_ agent: AgentKind) -> some View {
        let on = selected == agent

        return Button {
            Haptics.tick()
            selected = agent
        } label: {
            HStack(spacing: 6) {
                Image(agent.markAsset)
                    .renderingMode(agent.keepsOwnColor ? .original : .template)
                    .resizable()
                    .scaledToFit()
                    .frame(width: 16, height: 16)
                Text(agent.displayName).font(.r4(14, .medium))
            }
            .foregroundStyle(on ? Color.r4(\.text) : Color.r4(\.muted))
            .padding(.horizontal, 12)
            .frame(minHeight: 40)
            .background(on ? Color.r4(\.raised) : Color.r4(\.panel))
            .clipShape(RoundedRectangle(cornerRadius: R4Theme.radii.button))
            .overlay(
                RoundedRectangle(cornerRadius: R4Theme.radii.button)
                    .stroke(on ? Color.r4(\.strongLine) : Color.r4(\.line), lineWidth: 1)
            )
            .r4TapArea()
        }
        .buttonStyle(.plain)
        .accessibilityLabel(agent.displayName)
        .accessibilityAddTraits(on ? .isSelected : [])
    }
}
