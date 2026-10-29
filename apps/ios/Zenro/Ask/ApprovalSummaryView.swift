import SwiftUI

/* reports once the whole summary has been on screen */
struct ApprovalSummaryView: View {
    let text: String
    @Binding var reachedEnd: Bool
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
                .padding(14)
                .textSelection(.enabled)
                .background(GeometryReader { proxy in
                    Color.clear.preference(key: SummaryEndKey.self, value: proxy.frame(in: .named("summary")))
                })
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
        .onPreferenceChange(SummaryEndKey.self) { frame in
            contentMaxY = frame.maxY
            contentHeight = frame.height
            update()
        }
        .frame(maxHeight: contentHeight)
        .r4Panel()
        .accessibilityIdentifier("approval-summary")
    }

    private func update() {
        let atEnd = viewport > 0 && contentMaxY <= viewport + 1

        if atEnd, !reachedEnd {
            reachedEnd = true
        }
    }
}

private struct SummaryEndKey: PreferenceKey {
    static let defaultValue = CGRect(x: 0, y: 0, width: 0, height: CGFloat.infinity)

    static func reduce(value: inout CGRect, nextValue: () -> CGRect) {
        value = nextValue()
    }
}
