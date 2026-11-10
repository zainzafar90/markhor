import SwiftUI
import UIKit

struct FileTextScreen: View {
    @ObservedObject var model: FilesModel
    let path: String

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(path).font(.r4(14, .medium)).foregroundStyle(Color.r4(\.text))
                .lineLimit(2).truncationMode(.head).padding(16)
            RowDivider()
            ScrollView { content }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .navigationTitle((path as NSString).lastPathComponent)
        .navigationBarTitleDisplayMode(.inline)
        .task { await model.read(path) }
    }

    @ViewBuilder
    private var content: some View {
        switch model.file {
        case nil:
            ProgressView().frame(maxWidth: .infinity).padding(.top, 40)
        case .failure(let failure):
            note(failure.message, color: \.failed)
        case .success(let file):
            body(file.body)
        }
    }

    @ViewBuilder
    private func body(_ body: FileBody) -> some View {
        switch body {
        case .binary:
            note("This file is not text, so it cannot be shown here.", color: \.muted)
        case .tooLarge(let bytes):
            note("This file is too large to show here (\(ByteCountFormatter.string(fromByteCount: Int64(bytes), countStyle: .file))).", color: \.muted)
        case .text(let lines, let cut):
            if cut { note("Showing the first \(lines.count) lines.", color: \.muted) }
            FileLinesView(lines: lines)
        }
    }

    private func note(_ text: String, color: KeyPath<R4Palette, UInt32>) -> some View {
        Text(text).font(.r4(14)).foregroundStyle(Color.r4(color)).padding(16)
    }
}

struct FileLinesView: View {
    let lines: [String]

    var body: some View {
        ScrollView(.horizontal, showsIndicators: true) {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                    Text(line.isEmpty ? " " : line.replacingOccurrences(of: "\t", with: "    "))
                        .font(.r4Mono(12)).foregroundStyle(Color.r4(\.text))
                        .fixedSize().padding(.horizontal, 12)
                }
            }
        }
    }
}
