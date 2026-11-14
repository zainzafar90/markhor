import SwiftUI

struct ChatArtifactActions {
    var thumbnail: (String) async -> UIImage?
    var open: (ArtifactEntry) -> Void
    var jump: (ArtifactEntry) -> Void
}

/* the thumbnail loads only while the row is on screen */
private struct ChatArtifactThumb: View {
    let entry: ArtifactEntry
    let load: (String) async -> UIImage?
    @Binding var failed: Bool
    @State private var picture: UIImage?

    var body: some View {
        ZStack {
            Color.r4(\.panel)
            if let picture {
                Image(uiImage: picture).resizable().scaledToFill()
            } else {
                Image(systemName: entry.page ? "play.rectangle" : "doc")
                    .font(.system(size: 18))
                    .foregroundStyle(Color.r4(\.faint))
            }
        }
        .frame(width: 44, height: 44)
        .clipShape(RoundedRectangle(cornerRadius: 8))
        .overlay(RoundedRectangle(cornerRadius: 8).stroke(Color.r4(\.line), lineWidth: 1))
        .task {
            guard entry.kind == .image, !ChatArtifactsRules.goneByRule(entry) else {
                return
            }

            picture = await load(entry.path)
            failed = picture == nil
        }
    }
}

struct ChatArtifactRow: View {
    let entry: ArtifactEntry
    let actions: ChatArtifactActions
    @State private var failed = false

    private var gone: Bool {
        failed || ChatArtifactsRules.goneByRule(entry)
    }

    var body: some View {
        HStack(spacing: 4) {
            Button { actions.open(entry) } label: { content }
                .buttonStyle(.plain)
                .disabled(gone)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(ChatArtifactsRules.rowLabel(entry, gone: gone))
            Button { actions.jump(entry) } label: {
                Image(systemName: "arrow.up")
                    .font(.system(size: 14, weight: .medium))
                    .foregroundStyle(Color.r4(\.muted))
                    .frame(width: 44, height: 44)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Jump to message with \(entry.name)")
            .accessibilityHint(ChatArtifactsRules.jumpHint(entry) ?? "")
        }
        .overlay(alignment: .bottom) {
            Rectangle().fill(Color.r4(\.line)).frame(height: 1)
        }
    }

    private var content: some View {
        HStack(spacing: 12) {
            ChatArtifactThumb(entry: entry, load: actions.thumbnail, failed: $failed)
            VStack(alignment: .leading, spacing: 2) {
                Text(entry.name)
                    .font(.r4(16))
                    .foregroundStyle(Color.r4(\.text))
                    .lineLimit(1)
                    .truncationMode(.middle)
                if let detail = ChatArtifactsRules.detail(entry) {
                    Text(detail)
                        .font(.r4(13))
                        .foregroundStyle(Color.r4(\.muted))
                        .lineLimit(1)
                        .truncationMode(.tail)
                }
            }
            Spacer(minLength: 8)
            if entry.page && !gone {
                pageMark
            }
            Text(gone ? "not available" : ChatFileCardRules.sizeText(entry.size))
                .font(.r4(13))
                .foregroundStyle(Color.r4(\.muted))
        }
        .padding(.vertical, 8)
        .contentShape(Rectangle())
    }

    private var pageMark: some View {
        Text("Page")
            .font(.r4(12, .semibold))
            .foregroundStyle(Color.r4(\.accent))
            .padding(.horizontal, 8)
            .frame(height: 22)
            .overlay(Capsule().stroke(Color.r4(\.line), lineWidth: 1))
    }
}
