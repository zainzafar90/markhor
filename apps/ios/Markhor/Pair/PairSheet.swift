import SwiftUI
import VisionKit

struct PairSheet: View {
    @StateObject var viewModel: PairViewModel
    @ObservedObject var model: AppModel
    let close: (() -> Void)?
    @State private var scanning = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                HStack(alignment: .firstTextBaseline) {
                    Text("Pair this phone").font(.r4(28, .semibold)).foregroundStyle(Color.r4(\.text))
                    Spacer()
                    if let close {
                        Button("Close", action: close).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
                    }
                }
                if model.unpairedNotice {
                    notice("This phone was unpaired.")
                }
                switch viewModel.phase {
                case .entry:
                    entry
                case .confirm(let preview):
                    PairConfirmView(preview: preview, claiming: false, pair: claim, cancel: viewModel.cancel)
                case .claiming(let preview):
                    PairConfirmView(preview: preview, claiming: true, pair: {}, cancel: {})
                }
                if let error = viewModel.error {
                    Text(error).font(.r4(14)).foregroundStyle(Color.r4(\.failed))
                }
            }
            .padding(.horizontal, 20)
            .padding(.top, 56)
        }
        .scrollDismissesKeyboard(.interactively)
        .background(Color.r4(\.ground).ignoresSafeArea())
        .fullScreenCover(isPresented: $scanning) {
            PairScannerScreen(found: { viewModel.scanned($0) }, close: { scanning = false })
        }
    }

    private var entry: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("On your Mac, copy the pairing link from Markhor. Paste it here or scan its QR code.")
                .font(.r4(16)).foregroundStyle(Color.r4(\.muted))
            TextField("", text: $viewModel.text, prompt: Text("https://mac.tailnet.ts.net/#pair=\u{2026}").foregroundStyle(Color.r4(\.faint)), axis: .vertical)
                .font(.r4Mono(14))
                .lineLimit(3...5)
                .autocorrectionDisabled()
                .textInputAutocapitalization(.never)
                .keyboardType(.URL)
                .padding(14)
                .r4Panel()
                .accessibilityIdentifier("pair-field")
            HStack(spacing: 12) {
                Button { viewModel.paste() } label: { label("Paste", .clipboard) }
                    .buttonStyle(R4ButtonStyle(kind: .secondary))
                    .accessibilityIdentifier("pair-paste")
                if DataScannerViewController.isSupported {
                    Button { scanning = true } label: { label("Scan QR", .scan) }
                        .buttonStyle(R4ButtonStyle(kind: .secondary))
                }
            }
            Button("Continue") { viewModel.review() }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(viewModel.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
        }
    }

    private func label(_ title: String, _ icon: LucideIcon) -> some View {
        HStack(spacing: 8) {
            Image.lucide(icon).resizable().frame(width: 18, height: 18)
            Text(title)
        }
    }

    private func notice(_ text: String) -> some View {
        Text(text)
            .font(.r4(14, .medium))
            .foregroundStyle(Color.r4(\.needsYou))
            .padding(12)
            .frame(maxWidth: .infinity, alignment: .leading)
            .r4Panel()
    }

    private func claim() {
        Task { await viewModel.claim() }
    }
}
