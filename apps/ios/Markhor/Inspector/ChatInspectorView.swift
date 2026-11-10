import SwiftUI

struct ChatInspectorView: View {
    @ObservedObject var state: ChatInspectorState
    @ObservedObject var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                if state.rows.isEmpty {
                    Text("Details appear when a chat is open.").font(.r4(15)).foregroundStyle(Color.r4(\.faint))
                }
                Text(state.title).font(.r4(16, .semibold)).foregroundStyle(Color.r4(\.text)).lineLimit(2)
                ForEach(state.rows, id: \.label) { row in
                    HStack {
                        Text(row.label).font(.r4(13)).foregroundStyle(Color.r4(\.muted))
                        Spacer()
                        Text(row.value).font(.r4(15)).foregroundStyle(Color.r4(\.text)).lineLimit(1)
                    }
                    .accessibilityElement(children: .combine)
                }
                if let island = model.usage {
                    Text("Usage").font(.r4(13, .semibold)).foregroundStyle(Color.r4(\.muted))
                    UsageLimitRow(limit: island.primary)
                }
            }
            .padding(16)
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .overlay(alignment: .leading) { Rectangle().fill(Color.r4(\.line)).frame(width: 1) }
    }
}
