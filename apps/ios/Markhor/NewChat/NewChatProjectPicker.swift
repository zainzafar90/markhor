import SwiftUI

struct NewChatProjectPicker: View {
    @ObservedObject var viewModel: NewChatViewModel
    let done: () -> Void
    @State private var search = ""
    @State private var adding = false

    private var shown: [ProjectOption] {
        let wanted = search.trimmingCharacters(in: .whitespaces)

        return wanted.isEmpty
            ? viewModel.projects
            : viewModel.projects.filter {
                $0.name.localizedCaseInsensitiveContains(wanted) || $0.pathLabel.localizedCaseInsensitiveContains(wanted)
            }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            header
            TextField("Search projects", text: $search)
                .font(.r4(16))
                .foregroundStyle(Color.r4(\.text))
                .autocorrectionDisabled()
                .textInputAutocapitalization(.never)
                .padding(12)
                .r4Panel()
                .accessibilityIdentifier("new-chat-project-search")
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    VStack(spacing: 0) {
                        if search.isEmpty {
                            row(id: nil, name: "No project", path: "A scratch folder")
                            RowDivider()
                        }
                        ForEach(shown, id: \.id) { project in
                            row(id: project.id, name: project.name, path: project.pathLabel)
                            RowDivider()
                        }
                        addRow
                    }
                    .r4Panel()
                }
            }
            .scrollDismissesKeyboard(.interactively)
        }
        .padding(.horizontal, 12)
        .padding(.top, 16)
        .tint(Color.r4(\.text))
        .background(Color.r4(\.ground).ignoresSafeArea())
        .toolbar(.hidden, for: .navigationBar)
        .navigationDestination(isPresented: $adding) {
            NewChatFolderPicker(model: viewModel.folders(), done: finishAdding)
        }
    }

    private var header: some View {
        HStack {
            Button(action: done) {
                Image.lucide(.arrowLeft).resizable().frame(width: 18, height: 18).frame(width: 44, height: 44)
            }
            .accessibilityLabel("Back")
            Text("Choose project").font(.r4(20, .semibold))
            Spacer()
        }
        .foregroundStyle(Color.r4(\.text))
    }

    private var addRow: some View {
        Button {
            Haptics.tick()
            adding = true
        } label: {
            HStack(spacing: 10) {
                Image.lucide(.plus).resizable().frame(width: 16, height: 16)
                Text("Add a folder").font(.r4(16, .medium))
                Spacer(minLength: 0)
            }
            .foregroundStyle(Color.r4(\.text))
            .padding(14)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("new-chat-add-folder")
    }

    private func finishAdding(_ project: ProjectOption) {
        viewModel.added(project)
        adding = false
        done()
    }

    private func row(id: String?, name: String, path: String) -> some View {
        Button {
            Haptics.tick()
            viewModel.choose(project: id)
            done()
        } label: {
            HStack(spacing: 10) {
                Circle().fill(Color(uiColor: DeckProjectColor.color(for: id))).frame(width: 8, height: 8)
                Text(name).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
                Text(path).font(.r4Mono(13)).foregroundStyle(Color.r4(\.faint)).lineLimit(1)
                Spacer(minLength: 0)
                if viewModel.projectId == id {
                    Image.lucide(.check).resizable().frame(width: 16, height: 16).foregroundStyle(Color.r4(\.text))
                }
            }
            .padding(14)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("project-\(name)")
    }
}
