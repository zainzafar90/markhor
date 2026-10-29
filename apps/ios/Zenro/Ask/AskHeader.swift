import SwiftUI

/* agent mark, then project > chat */
struct AskHeader: View {
    let agent: AgentKind
    let project: String?
    let chat: String

    var body: some View {
        HStack(spacing: 8) {
            AgentMark(agent: agent, size: 16)
            Text(trail)
                .font(.r4(14))
                .foregroundStyle(Color.r4(\.muted))
                .lineLimit(2)
        }
    }

    private var trail: String {
        guard let project else {
            return chat
        }

        return "\(project) \u{203A} \(chat)"
    }
}
