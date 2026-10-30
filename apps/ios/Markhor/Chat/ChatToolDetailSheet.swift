import SwiftUI

struct ChatToolDetailSheet: View {
    let detail: ToolDetail
    let close: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                HStack {
                    Text(detail.name).font(.r4Mono(18, .medium)).foregroundStyle(Color.r4(\.text))
                    if detail.failed {
                        Text("Failed").font(.r4(13, .medium)).foregroundStyle(Color.r4(\.failed))
                    }
                    Spacer()
                    Button("Done", action: close).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
                }
                .padding(.top, 12)
                block("Input", detail.input)
                if let output = detail.output {
                    block("Output", output)
                } else {
                    Text("No output yet.").font(.r4(14)).foregroundStyle(Color.r4(\.faint))
                }
                if detail.truncated {
                    Text("Long output was cut short.").font(.r4(13)).foregroundStyle(Color.r4(\.needsYou))
                }
            }
            .padding(.horizontal, 16)
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
    }

    private func block(_ label: String, _ text: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(label).font(.r4(13, .semibold)).foregroundStyle(Color.r4(\.muted))
            ScrollView(.horizontal, showsIndicators: false) {
                Text(text).font(.r4Mono(13)).foregroundStyle(Color.r4(\.text)).padding(12).textSelection(.enabled)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .r4Panel()
        }
    }
}
