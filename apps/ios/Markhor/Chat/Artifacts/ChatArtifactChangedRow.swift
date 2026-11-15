import SwiftUI

/* small outlined tag: Page, edited */
struct ChatArtifactMark: View {
    let text: String
    let accent: Bool

    var body: some View {
        Text(text)
            .font(.r4(12, .semibold))
            .foregroundStyle(Color.r4(accent ? \.accent : \.muted))
            .padding(.horizontal, 8)
            .frame(height: 22)
            .overlay(Capsule().stroke(Color.r4(\.line), lineWidth: 1))
    }
}

/* a file the agent created or edited; opens its diff */
struct ChatArtifactChangedRow: View {
    let entry: ChangedEntry
    let actions: ChatArtifactActions

    var body: some View {
        HStack(spacing: 4) {
            Button { actions.openChanged(entry) } label: { content }
                .buttonStyle(.plain)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(ChatArtifactsRules.changedLabel(entry))
            jump
        }
        .overlay(alignment: .bottom) {
            Rectangle().fill(Color.r4(\.line)).frame(height: 1)
        }
    }

    /* the slot stays so counts line up without a turn */
    @ViewBuilder
    private var jump: some View {
        if entry.rowKey == nil {
            Color.clear.frame(width: 44, height: 44)
        } else {
            Button { actions.jumpChanged(entry) } label: {
                Image(systemName: "arrow.up")
                    .font(.system(size: 14, weight: .medium))
                    .foregroundStyle(Color.r4(\.muted))
                    .frame(width: 44, height: 44)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Jump to message that changed \(entry.name)")
            .accessibilityHint(ChatArtifactsRules.jumpHint(from: entry.from) ?? "")
        }
    }

    private var content: some View {
        HStack(spacing: 12) {
            Image(systemName: "doc")
                .font(.system(size: 18))
                .foregroundStyle(Color.r4(\.faint))
                .frame(width: 44, height: 44)
                .background(Color.r4(\.panel), in: RoundedRectangle(cornerRadius: 8))
                .overlay(RoundedRectangle(cornerRadius: 8).stroke(Color.r4(\.line), lineWidth: 1))
            VStack(alignment: .leading, spacing: 2) {
                Text(entry.name)
                    .font(.r4(16))
                    .foregroundStyle(Color.r4(\.text))
                    .lineLimit(1)
                    .truncationMode(.middle)
                if !entry.folder.isEmpty {
                    Text(entry.folder)
                        .font(.r4(13))
                        .foregroundStyle(Color.r4(\.muted))
                        .lineLimit(1)
                        .truncationMode(.head)
                }
            }
            Spacer(minLength: 8)
            counts
        }
        .padding(.vertical, 8)
        .contentShape(Rectangle())
    }

    @ViewBuilder
    private var counts: some View {
        if entry.created {
            Text("new").font(.r4(13)).foregroundStyle(Color.r4(\.muted))
        } else if let added = entry.additions {
            HStack(spacing: 6) {
                Text("+\(added)").foregroundStyle(Color.r4(\.done))
                Text("\u{2212}\(entry.deletions ?? 0)").foregroundStyle(Color.r4(\.failed))
            }
            .font(.r4Mono(13))
        }
    }
}
