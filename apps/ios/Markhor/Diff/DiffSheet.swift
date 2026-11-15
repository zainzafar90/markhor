import SwiftUI

struct DiffSheet: View {
    @StateObject var model: DiffModel
    @StateObject var git: DiffGitModel
    @StateObject var branch: DiffBranchModel
    let close: () -> Void
    /* a file's patch screen, pushed at once */
    @State private var path: [String]

    init(model: DiffModel, git: DiffGitModel, branch: DiffBranchModel, opening: String? = nil, close: @escaping () -> Void) {
        _model = StateObject(wrappedValue: model)
        _git = StateObject(wrappedValue: git)
        _branch = StateObject(wrappedValue: branch)
        _path = State(initialValue: opening.map { [$0] } ?? [])
        self.close = close
    }

    var body: some View {
        NavigationStack(path: $path) {
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    header
                    content
                }
                .padding(.horizontal, 16)
            }
            .refreshable { await model.load() }
            .background(Color.r4(\.ground).ignoresSafeArea())
            .toolbar(.hidden, for: .navigationBar)
            .navigationDestination(for: String.self) { path in
                DiffPatchScreen(model: model, path: path)
            }
        }
        .task { await model.load() }
        .onChange(of: branch.changing) { _, changing in git.setLocked(changing) }
    }

    private var header: some View {
        HStack {
            Text("Changes").font(.r4(24, .semibold)).foregroundStyle(Color.r4(\.text))
            Spacer()
            R4HeaderButton(title: "Done", action: close)
        }
        .padding(.top, 12)
        .padding(.bottom, 8)
    }

    @ViewBuilder
    private var content: some View {
        switch model.phase {
        case .loading:
            ProgressView().frame(maxWidth: .infinity).padding(.top, 40)
        case .failed(let message):
            note(message, color: \.failed)
        case .ready(let view):
            ready(view)
        }
    }

    @ViewBuilder
    private func ready(_ view: DiffView) -> some View {
        note(DiffText.summary(view), color: \.muted)
        DiffBranchPanel(branch: branch, viewBranch: view.branch)
        DiffGitBar(git: git)

        if let problem = model.problem {
            note(problem, color: \.failed)
        }

        if view.files.isEmpty {
            note("Nothing has changed yet.", color: \.muted)
        }

        ForEach(view.files, id: \.path) { file in
            RowDivider()
            NavigationLink(value: file.path) { DiffFileRow(file: file) }.buttonStyle(.plain)
        }

        RowDivider()
    }

    private func note(_ text: String, color: KeyPath<R4Palette, UInt32>) -> some View {
        Text(text).font(.r4(14)).foregroundStyle(Color.r4(color)).padding(.vertical, 10)
    }
}
