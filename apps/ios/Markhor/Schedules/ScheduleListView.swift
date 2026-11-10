import SwiftUI

struct ScheduleListView: View {
    @StateObject private var model: ScheduleListModel

    init(model: AppModel, serverId: String) {
        _model = StateObject(wrappedValue: ScheduleListModel(model: model, serverId: serverId))
    }

    var body: some View {
        ScrollView {
            content.frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 16)
        }
        .refreshable { await model.load() }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .navigationTitle("Schedules")
        .navigationBarTitleDisplayMode(.inline)
        .task { await model.load() }
    }

    @ViewBuilder
    private var content: some View {
        switch model.phase {
        case .loading:
            note("Loading schedules", color: \.muted)
        case .failed(let message):
            note(message, color: \.failed)
        case .loaded(let rows) where rows.isEmpty:
            note("No schedules on this server.", color: \.muted)
        case .loaded(let rows):
            LazyVStack(spacing: 0) {
                ForEach(rows, id: \.taskId) { row in
                    ScheduleRowView(row: row)
                    RowDivider()
                }
            }
        }
    }

    private func note(_ text: String, color: KeyPath<R4Palette, UInt32>) -> some View {
        Text(text).font(.r4(15)).foregroundStyle(Color.r4(color)).padding(.vertical, 14)
    }
}

struct ScheduleRowView: View {
    let row: ScheduleRow

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(row.name).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text)).lineLimit(1)
                Spacer()
                Text(row.enabled ? "On" : "Off").font(.r4(13)).foregroundStyle(Color.r4(row.enabled ? \.text : \.faint))
            }
            Text(ScheduleText.next(row)).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).lineLimit(1)
            Text(ScheduleText.last(row)).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).lineLimit(2)
        }
        .padding(.vertical, 14)
        .accessibilityElement(children: .combine)
    }
}
