import SwiftUI

struct NewChatFolderPicker: View {
    @StateObject var model: NewChatFolderModel
    let done: (ProjectOption) -> Void
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            header
            ScrollView {
                LazyVStack(spacing: 0) {
                    if model.canGoUp {
                        folderRow(name: "Up one folder", isGit: false) { await model.goUp() }
                        RowDivider()
                    }
                    ForEach(model.page?.entries ?? [], id: \.name) { entry in
                        folderRow(name: entry.name, isGit: entry.isGitRepo) { await model.enter(entry.name) }
                        RowDivider()
                    }
                    if model.page?.nextCursor != nil {
                        /* a tap; each page rereads the folder */
                        moreRow
                    }
                }
                .r4Panel()
            }
            if let error = model.error {
                Text(error).font(.r4(14)).foregroundStyle(Color.r4(\.failed)).accessibilityIdentifier("new-chat-folder-error")
            }
            Button(model.opening ? "Adding…" : "Use this folder") { Task { await use() } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(!model.canUse)
                .accessibilityIdentifier("new-chat-use-folder")
        }
        .padding(.horizontal, 12)
        .padding(.top, 16)
        .padding(.bottom, 8)
        .background(Color.r4(\.ground).ignoresSafeArea())
        .toolbar(.hidden, for: .navigationBar)
        .task { await model.load() }
        .onDisappear { model.leave() }
    }

    private var header: some View {
        HStack {
            Button {
                dismiss()
            } label: {
                Image.lucide(.arrowLeft).resizable().frame(width: 18, height: 18).frame(width: 44, height: 44)
            }
            .accessibilityLabel("Back")
            Text(model.title).font(.r4(20, .semibold)).lineLimit(1)
            Spacer()
        }
        .foregroundStyle(Color.r4(\.text))
    }

    private var moreRow: some View {
        Button {
            Haptics.tick()
            Task { await model.loadMore() }
        } label: {
            Text("Show more")
                .font(.r4(16, .medium))
                .foregroundStyle(Color.r4(\.muted))
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(14)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("folder-more")
    }

    private func folderRow(name: String, isGit: Bool, action: @escaping () async -> Void) -> some View {
        Button {
            Haptics.tick()
            Task { await action() }
        } label: {
            HStack(spacing: 10) {
                Image(systemName: "folder").foregroundStyle(Color.r4(\.muted))
                Text(name).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text)).lineLimit(1)
                Spacer(minLength: 0)
                if isGit {
                    Text("Git").font(.r4(13)).foregroundStyle(Color.r4(\.faint))
                }
            }
            .padding(14)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("folder-\(name)")
    }

    private func use() async {
        if let project = await model.open() {
            Haptics.tick()
            done(project)
        }
    }
}
