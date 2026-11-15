import SwiftUI

struct ChatArtifactsSheet: View {
    @ObservedObject var model: ChatArtifactsModel
    let actions: ChatArtifactActions
    let close: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    shown
                    changed
                }
                .padding(.leading, 16)
                .padding(.trailing, 8)
            }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .task { await model.reload() }
    }

    /* headings only when there is something to tell apart */
    @ViewBuilder
    private var shown: some View {
        if !model.list.changed.isEmpty && !model.list.shown.isEmpty {
            heading("Shown")
        }

        ForEach(model.list.shown, id: \.path) { entry in
            ChatArtifactRow(entry: entry, actions: actions)
        }
    }

    @ViewBuilder
    private var changed: some View {
        if !model.list.changed.isEmpty {
            heading("Changed")
        }

        ForEach(model.list.changed, id: \.path) { entry in
            ChatArtifactChangedRow(entry: entry, actions: actions)
        }

        if model.list.more > 0 {
            Text(ChatArtifactsRules.moreChanged(model.list.more))
                .font(.r4(13))
                .foregroundStyle(Color.r4(\.muted))
                .padding(.vertical, 10)
        }
    }

    private func heading(_ title: String) -> some View {
        Text(title)
            .font(.r4(13, .semibold))
            .foregroundStyle(Color.r4(\.muted))
            .padding(.top, 14)
            .padding(.bottom, 4)
            .accessibilityAddTraits(.isHeader)
    }

    private var header: some View {
        ZStack {
            Text("Artifacts")
                .font(.r4(17, .semibold))
                .foregroundStyle(Color.r4(\.text))
                .accessibilityAddTraits(.isHeader)
            HStack {
                Button(action: close) {
                    Image(systemName: "xmark")
                        .font(.system(size: 15, weight: .semibold))
                        .foregroundStyle(Color.r4(\.text))
                        .frame(width: 44, height: 44)
                        .background(Color.r4(\.raised), in: Circle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Close")
                Spacer()
            }
        }
        .padding(.horizontal, 12)
        .padding(.top, 14)
        .padding(.bottom, 4)
    }
}
