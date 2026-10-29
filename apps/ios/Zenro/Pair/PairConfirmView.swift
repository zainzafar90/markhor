import SwiftUI

/* names the host and waits for a tap before the code is spent */
struct PairConfirmView: View {
    let preview: PairPreview
    let claiming: Bool
    let pair: () -> Void
    let cancel: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            VStack(alignment: .leading, spacing: 6) {
                Text("Pair this phone with \(preview.host)?")
                    .font(.r4(20, .semibold)).foregroundStyle(Color.r4(\.text))
                Text(preview.origin).font(.r4Mono(13)).foregroundStyle(Color.r4(\.muted))
                Text("Only pair with a Mac or server you set up.").font(.r4(14)).foregroundStyle(Color.r4(\.muted))
            }
            .padding(16)
            .frame(maxWidth: .infinity, alignment: .leading)
            .r4Panel()
            HStack(spacing: 12) {
                Button("Cancel", action: cancel)
                    .buttonStyle(R4ButtonStyle(kind: .secondary))
                    .disabled(claiming)
                Button(claiming ? "Pairing\u{2026}" : "Pair", action: pair)
                    .buttonStyle(R4ButtonStyle(kind: .primary))
                    .disabled(claiming)
                    .accessibilityIdentifier("pair-confirm")
            }
        }
    }
}
