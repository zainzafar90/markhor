import SwiftUI

struct DiffFileRow: View {
    let file: DiffFileView

    var body: some View {
        HStack(spacing: 10) {
            VStack(alignment: .leading, spacing: 2) {
                Text(DiffText.fileName(file.path)).font(.r4(16)).foregroundStyle(Color.r4(\.text)).lineLimit(1)
                Text(detail).font(.r4(12)).foregroundStyle(Color.r4(\.muted)).lineLimit(1).truncationMode(.head)
            }
            Spacer(minLength: 8)
            counts
            Image.lucide(.chevronRight).resizable().frame(width: 14, height: 14).foregroundStyle(Color.r4(\.muted))
        }
        .padding(.vertical, 12)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
    }

    private var detail: String {
        let word = DiffText.stateWord(file.state)

        if let old = file.oldPath, file.state == .renamed {
            return "\(word) from \(old)"
        }

        return [word, DiffText.folder(file.path)].compactMap { $0 }.joined(separator: " \u{00B7} ")
    }

    @ViewBuilder
    private var counts: some View {
        if let added = file.additions, let removed = file.deletions {
            HStack(spacing: 6) {
                Text("+\(added)").foregroundStyle(Color.r4(\.done))
                Text("\u{2212}\(removed)").foregroundStyle(Color.r4(\.failed))
            }
            .font(.r4Mono(13))
        }
    }
}
