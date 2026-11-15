import SwiftUI

/* image cache only; chats stay on the server */
struct SettingsStorageSection: View {
    @State private var bytes: Int?

    var body: some View {
        HStack {
            Text("Image cache").font(.r4(16)).foregroundStyle(Color.r4(\.text))
            Spacer()
            Text(bytes.map(Self.sizeText) ?? " ").font(.r4Mono(14)).foregroundStyle(Color.r4(\.muted))
        }
        .padding(14)
        .accessibilityElement(children: .combine)
        RowDivider()
        Button(action: clear) {
            HStack {
                Text("Clear image cache").font(.r4(16))
                Spacer()
            }
            .padding(14)
            .foregroundStyle(Color.r4(\.text))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(bytes == 0)
        .task { await measure() }
    }

    static func sizeText(_ bytes: Int) -> String {
        bytes == 0 ? "Empty" : ByteCountFormatter.string(fromByteCount: Int64(bytes), countStyle: .file)
    }

    private func clear() {
        Task {
            await Task.detached { ChatImageDisk.shared.clear() }.value
            await measure()
        }
    }

    private func measure() async {
        bytes = await Task.detached { ChatImageDisk.shared.usedBytes() }.value
    }
}
