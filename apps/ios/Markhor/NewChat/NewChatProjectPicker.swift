import SwiftUI

struct NewChatProjectPicker: View {
    @ObservedObject var viewModel: NewChatViewModel
    let done: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                Button(action: done) {
                    Image.lucide(.arrowLeft).resizable().frame(width: 18, height: 18).frame(width: 44, height: 44)
                }
                .accessibilityLabel("Back")
                Text("Project").font(.r4(20, .semibold))
                Spacer()
            }
            .foregroundStyle(Color.r4(\.text))
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    VStack(spacing: 0) {
                        row(id: nil, name: "No project", path: "A scratch folder")
                        ForEach(viewModel.projects, id: \.id) { project in
                            RowDivider()
                            row(id: project.id, name: project.name, path: project.pathLabel)
                        }
                    }
                    .r4Panel()
                    if viewModel.projects.isEmpty {
                        Text("No projects yet. Add one on another device.").font(.r4(14)).foregroundStyle(Color.r4(\.muted))
                    }
                }
            }
        }
        .padding(.horizontal, 12)
        .background(Color.r4(\.ground).ignoresSafeArea())
        .toolbar(.hidden, for: .navigationBar)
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
