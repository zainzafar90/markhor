import SwiftUI

struct FilesSheet: View {
    @StateObject private var model: FilesModel
    @State private var path: [String]
    private let close: () -> Void

    init(model: FilesModel, opening file: String? = nil, close: @escaping () -> Void) {
        _model = StateObject(wrappedValue: model)
        _path = State(initialValue: file.map { [$0] } ?? [])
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
            .refreshable { await model.reload() }
            .background(Color.r4(\.ground).ignoresSafeArea())
            .toolbar(.hidden, for: .navigationBar)
            .navigationDestination(for: String.self) { file in
                FileTextScreen(model: model, path: file)
            }
        }
        .task { await model.open("") }
    }

    private var header: some View {
        HStack {
            Text("Files").font(.r4(24, .semibold)).foregroundStyle(Color.r4(\.text))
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
        case .folder(let view):
            folder(view)
        }
    }

    @ViewBuilder
    private func folder(_ view: FolderView) -> some View {
        note(view.folder.isEmpty ? "Workspace" : view.folder, color: \.muted)

        if let parent = view.parent {
            RowDivider()
            Button { Task { await model.open(parent) } } label: {
                FileRow(name: "..", isFolder: true)
            }
            .buttonStyle(.plain)
        }

        if view.truncated {
            note("The list is cut short.", color: \.muted)
        }

        ForEach(view.entries, id: \.path) { entry in
            RowDivider()
            if entry.isFolder {
                Button { Task { await model.open(entry.path) } } label: {
                    FileRow(name: entry.name, isFolder: true)
                }
                .buttonStyle(.plain)
            } else {
                NavigationLink(value: entry.path) { FileRow(name: entry.name, isFolder: false) }.buttonStyle(.plain)
            }
        }

        RowDivider()
    }

    private func note(_ text: String, color: KeyPath<R4Palette, UInt32>) -> some View {
        Text(text).font(.r4(14)).foregroundStyle(Color.r4(color)).padding(.vertical, 10)
    }
}

/* fixed height keeps rows from shifting */
struct FileRow: View {
    let name: String
    let isFolder: Bool

    var body: some View {
        HStack(spacing: 10) {
            Image.lucide(isFolder ? .folder : .file).resizable().frame(width: 16, height: 16)
                .foregroundStyle(Color.r4(\.muted))
            Text(name).font(.r4(16)).foregroundStyle(Color.r4(\.text)).lineLimit(1)
            Spacer(minLength: 8)
            Image.lucide(.chevronRight).resizable().frame(width: 14, height: 14).foregroundStyle(Color.r4(\.muted))
        }
        .frame(height: 48)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
    }
}
