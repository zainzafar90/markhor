import SwiftUI
import UIKit

struct DiffPatchScreen: View {
    @ObservedObject var model: DiffModel
    let path: String

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(path).font(.r4(14, .medium)).foregroundStyle(Color.r4(\.text))
                .lineLimit(2).truncationMode(.head).padding(16)
            RowDivider()
            ScrollView { patch }.refreshable { await model.load() }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .navigationTitle(DiffText.fileName(path))
        .navigationBarTitleDisplayMode(.inline)
    }

    @ViewBuilder
    private var patch: some View {
        if let file = model.file(path) {
            if let note = DiffText.note(file.patch) {
                Text(note).font(.r4(14)).foregroundStyle(Color.r4(\.muted)).padding(16)
            } else if case .text(let lines) = file.patch {
                DiffLinesView(lines: lines)
            }
        } else if case .loading = model.phase {
            ProgressView().frame(maxWidth: .infinity).padding(.top, 40)
        } else {
            Text("This file is no longer changed.").font(.r4(14)).foregroundStyle(Color.r4(\.muted)).padding(16)
        }
    }
}

/* rows share one width so tints reach the longest line */
struct DiffLinesView: View {
    let lines: [DiffLine]
    private static let fontSize: CGFloat = 12
    private static let glyph = ("0" as NSString).size(
        withAttributes: [.font: UIFont.monospacedSystemFont(ofSize: fontSize, weight: .regular)]
    ).width

    var body: some View {
        ScrollView(.horizontal, showsIndicators: true) {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                    Text(DiffText.tabsToSpaces(line.text).isEmpty ? " " : DiffText.tabsToSpaces(line.text))
                        .font(.r4Mono(Self.fontSize))
                        .foregroundStyle(foreground(line.kind))
                        .fixedSize()
                        .padding(.horizontal, 12)
                        .frame(width: width, alignment: .leading)
                        .background(tint(line.kind))
                }
            }
        }
    }

    private var width: CGFloat {
        let longest = lines.reduce(0) { max($0, DiffText.tabsToSpaces($1.text).count) }

        return CGFloat(longest) * Self.glyph + 24
    }

    private func foreground(_ kind: DiffLineKind) -> Color {
        switch kind {
        case .add: DiffColours.current.add
        case .remove: DiffColours.current.remove
        case .hunk: Color.r4(\.working)
        case .meta: Color.r4(\.muted)
        case .context: Color.r4(\.text)
        }
    }

    private func tint(_ kind: DiffLineKind) -> Color {
        switch kind {
        case .add: DiffColours.current.add.opacity(0.12)
        case .remove: DiffColours.current.remove.opacity(0.12)
        default: Color.clear
        }
    }
}
