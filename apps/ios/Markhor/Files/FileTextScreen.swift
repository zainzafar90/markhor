import SwiftUI
import UIKit

struct FileTextScreen: View {
    @ObservedObject var model: FilesModel
    let path: String
    @State private var finding = false
    @State private var query = ""
    @State private var active = 0

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(path).font(.r4(14, .medium)).foregroundStyle(Color.r4(\.text))
                .lineLimit(2).truncationMode(.head).padding(16)
            RowDivider()
            ScrollViewReader { proxy in
                ScrollView { content(proxy) }.refreshable { await model.reloadFile(path) }
            }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .navigationTitle((path as NSString).lastPathComponent)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItemGroup(placement: .topBarTrailing) {
                Button("Find") { finding.toggle() }
                Button("Refresh") { Task { await model.reloadFile(path) } }
            }
        }
        .task { await model.read(path) }
    }

    @ViewBuilder
    private func content(_ proxy: ScrollViewProxy) -> some View {
        switch model.file {
        case nil:
            ProgressView().frame(maxWidth: .infinity).padding(.top, 40)
        case .failure(let failure):
            note(failure.message, color: \.failed)
        case .success(let file):
            if let problem = model.fileProblem { note(problem, color: \.failed) }
            body(file.body, proxy)
        }
    }

    @ViewBuilder
    private func body(_ body: FileBody, _ proxy: ScrollViewProxy) -> some View {
        switch body {
        case .binary:
            note("This file is not text, so it cannot be shown here.", color: \.muted)
        case .tooLarge(let bytes):
            note("This file is too large to show here (\(ByteCountFormatter.string(fromByteCount: Int64(bytes), countStyle: .file))).", color: \.muted)
        case .text(let lines, let cut):
            if cut { note("Showing the first \(lines.count) lines.", color: \.muted) }
            let matches = finding ? FileFind.matches(in: lines, query: query) : []
            let current = matches.indices.contains(active) ? matches[active].line : nil

            if finding {
                FileFindBar(
                    query: $query, count: matches.count, active: active,
                    onNext: { step(FileFind.next(active, of: matches.count), matches, lines, proxy) },
                    onPrevious: { step(FileFind.previous(active, of: matches.count), matches, lines, proxy) }
                )
                .onChange(of: query) {
                    let found = FileFind.matches(in: lines, query: query)

                    step(FileFind.first, found, lines, proxy)
                }
            }

            FileLinesView(lines: model.shown, current: current)
        }
    }

    private func step(_ next: Int, _ matches: [FindMatch], _ lines: [String], _ proxy: ScrollViewProxy) {
        active = next

        if matches.indices.contains(next) {
            let match = matches[next]

            proxy.scrollTo(match.line, anchor: FileFind.anchor(for: match, lines: lines))
        }
    }

    private func note(_ text: String, color: KeyPath<R4Palette, UInt32>) -> some View {
        Text(text).font(.r4(14)).foregroundStyle(Color.r4(color)).padding(16)
    }
}

struct FileLinesView: View {
    let lines: [AttributedString]
    var current: Int?

    var body: some View {
        ScrollView(.horizontal, showsIndicators: true) {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(Array(lines.enumerated()), id: \.offset) { index, line in
                    Text(line).fixedSize().padding(.horizontal, 12)
                        .background(index == current ? Color.r4(\.card) : Color.clear)
                        .id(index)
                }
            }
        }
    }
}
