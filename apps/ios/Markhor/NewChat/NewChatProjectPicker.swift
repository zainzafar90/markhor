import SwiftUI

struct NewChatProjectPicker: View {
    @ObservedObject var viewModel: NewChatViewModel
    let done: () -> Void
    @State private var search = ""
    @State private var addingTo: String?
    @State private var creatingIn: String?
    @State private var pullRequestsFor: PullRequestTarget?

    private func shown(_ group: ServerProjects) -> [ProjectOption] {
        let wanted = search.trimmingCharacters(in: .whitespaces)

        return wanted.isEmpty
            ? group.projects
            : group.projects.filter {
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
                    ForEach(viewModel.groups, id: \.serverId) { group in
                        section(group)
                    }
                }
            }
            .scrollDismissesKeyboard(.interactively)
        }
        .padding(.horizontal, 12)
        .padding(.top, 16)
        .tint(Color.r4(\.text))
        .background(Color.r4(\.ground).ignoresSafeArea())
        .toolbar(.hidden, for: .navigationBar)
        .navigationDestination(isPresented: isAdding) {
            if let server = addingTo {
                NewChatFolderPicker(model: viewModel.folders(server: server)) { finishAdding($0, server: server) }
            }
        }
        .navigationDestination(item: $pullRequestsFor) { target in
            PullRequestListView(model: viewModel.pullRequests(target))
        }
        .navigationDestination(isPresented: isCreating) {
            if let server = creatingIn {
                NewChatProjectForm(model: viewModel.projectCreator(server: server)) { finishAdding($0, server: server) }
            }
        }
    }

    private var isAdding: Binding<Bool> {
        Binding(get: { addingTo != nil }, set: { if !$0 { addingTo = nil } })
    }

    private var isCreating: Binding<Bool> {
        Binding(get: { creatingIn != nil }, set: { if !$0 { creatingIn = nil } })
    }

    @ViewBuilder
    private func section(_ group: ServerProjects) -> some View {
        if viewModel.several {
            Text(group.online ? group.name : "\(group.name) · Offline")
                .font(.r4(13, .semibold))
                .foregroundStyle(Color.r4(\.muted))
                .padding(.leading, 2)
        }
        if group.online {
            VStack(spacing: 0) {
                if search.isEmpty {
                    row(group, id: nil, name: "No project", path: "A scratch folder")
                    RowDivider()
                }
                ForEach(shown(group), id: \.id) { project in
                    row(group, id: project.id, name: project.name, path: project.pathLabel)
                    RowDivider()
                }
                addRow(group)
                RowDivider()
                createRow(group)
            }
            .r4Panel()
        }
    }

    private var header: some View {
        HStack {
            Text("Choose project").font(.r4(20, .semibold)).foregroundStyle(Color.r4(\.text))
            Spacer()
            R4HeaderButton(title: "Cancel", action: done)
        }
    }

    private func addRow(_ group: ServerProjects) -> some View {
        Button {
            Haptics.tick()
            addingTo = group.serverId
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

    private func createRow(_ group: ServerProjects) -> some View {
        Button {
            Haptics.tick()
            creatingIn = group.serverId
        } label: {
            HStack(spacing: 10) {
                Image.lucide(.plus).resizable().frame(width: 16, height: 16)
                Text("New project").font(.r4(16, .medium))
                Spacer(minLength: 0)
            }
            .foregroundStyle(Color.r4(\.text))
            .padding(14)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("new-chat-new-project")
    }

    private func finishAdding(_ project: ProjectOption, server: String) {
        viewModel.added(project, server: server)
        addingTo = nil
        creatingIn = nil
        done()
    }

    private func row(_ group: ServerProjects, id: String?, name: String, path: String) -> some View {
        HStack(spacing: 0) {
            chooseButton(group, id: id, name: name, path: path)
            if let id {
                pullRequestsButton(PullRequestTarget(serverId: group.serverId, projectId: id, name: name))
            }
        }
    }

    private func pullRequestsButton(_ target: PullRequestTarget) -> some View {
        Button {
            Haptics.tick()
            pullRequestsFor = target
        } label: {
            Text("PRs").font(.r4(13, .medium)).foregroundStyle(Color.r4(\.muted)).padding(.horizontal, 14).frame(minHeight: 44)
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Pull requests for \(target.name)")
    }

    private func chooseButton(_ group: ServerProjects, id: String?, name: String, path: String) -> some View {
        Button {
            Haptics.tick()
            viewModel.choose(server: group.serverId, project: id)
            done()
        } label: {
            HStack(spacing: 10) {
                ProjectMarkView(projectId: id, name: name)
                Text(name).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
                Text(path).font(.r4Mono(13)).foregroundStyle(Color.r4(\.faint)).lineLimit(1)
                Spacer(minLength: 0)
                if viewModel.isChosen(server: group.serverId, project: id) {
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
