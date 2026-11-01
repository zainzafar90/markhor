import SwiftUI

struct ApprovalSummaryView: View {
    private let padding: CGFloat = 14
    private let noticeSpace: CGFloat = 32
    let text: String
    @Binding var reachedEnd: Bool
    @Binding var overflows: Bool
    @State private var contentMaxY: CGFloat = .infinity
    @State private var viewport: CGFloat = 0
    @State private var contentHeight: CGFloat = .infinity

    var body: some View {
        ScrollViewReader { reader in
        ScrollView {
            Text(text)
                .font(.r4Mono(14))
                .foregroundStyle(Color.r4(\.text))
                .frame(maxWidth: .infinity, alignment: .leading)
                .textSelection(.enabled)
                .onGeometryChange(for: CGRect.self) { proxy in
                    proxy.frame(in: .named("summary"))
                } action: { frame in
                    contentMaxY = frame.maxY
                    contentHeight = frame.height + padding * 2
                    update()
                }
                .padding(padding)
                .id("summary-text")
        }
        .task { await ScrollCapture.toEnd(reader, id: "summary-text") }
        }
        .coordinateSpace(name: "summary")
        .background(GeometryReader { proxy in
            Color.clear.onChange(of: proxy.size.height, initial: true) { _, height in
                viewport = height
                update()
            }
        })
        .frame(maxHeight: contentHeight)
        .r4Panel()
        .accessibilityIdentifier("approval-summary")
    }

    /* the notice must not cause its own overflow */
    private func update() {
        guard viewport > 0, contentMaxY.isFinite else {
            return
        }

        overflows = contentMaxY > viewport + (overflows ? noticeSpace : 0) + 1

        if contentMaxY <= viewport + 1, !reachedEnd {
            reachedEnd = true
        }
    }
}
