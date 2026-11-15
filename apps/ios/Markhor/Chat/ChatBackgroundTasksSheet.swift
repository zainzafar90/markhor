import SwiftUI

/* the sheet follows the chat's list while it is open */
final class ChatBackgroundTasksModel: ObservableObject {
    @Published var tasks: [TaskLine]
    @Published var total: Int
    @Published var wakeup: UInt64?

    init(tasks: [TaskLine], total: Int, wakeup: UInt64?) {
        self.tasks = tasks
        self.total = total
        self.wakeup = wakeup
    }
}

struct ChatBackgroundTasksSheet: View {
    @ObservedObject var model: ChatBackgroundTasksModel
    let close: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    Text("Running")
                        .font(.r4(14, .medium))
                        .foregroundStyle(Color.r4(\.muted))
                        .padding(.vertical, 10)
                    ForEach(model.tasks, id: \.id) { task in
                        row(task)
                    }
                    if let more = ChatBackgroundRules.unlistedText(total: model.total, listed: model.tasks.count) {
                        Text(more)
                            .font(.r4(13))
                            .foregroundStyle(Color.r4(\.faint))
                            .padding(.vertical, 12)
                    }
                }
                .padding(.horizontal, 16)
            }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
    }

    private var header: some View {
        ZStack {
            Text("Background tasks").font(.r4(17, .semibold)).foregroundStyle(Color.r4(\.text))
            HStack {
                Button(action: close) {
                    Image(systemName: "xmark")
                        .font(.system(size: 15, weight: .semibold))
                        .foregroundStyle(Color.r4(\.text))
                        .frame(width: 44, height: 44)
                        .background(Color.r4(\.raised), in: Circle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Close")
                Spacer()
            }
        }
        .padding(.horizontal, 12)
        .padding(.top, 14)
        .padding(.bottom, 4)
    }

    private func row(_ task: TaskLine) -> some View {
        HStack(alignment: .top, spacing: 12) {
            Image(systemName: ChatBackgroundRules.symbol(task.kind))
                .font(.system(size: 15))
                .foregroundStyle(Color.r4(\.muted))
                .frame(width: 22, height: 22)
            VStack(alignment: .leading, spacing: 2) {
                Text(task.description)
                    .font(.r4(16))
                    .foregroundStyle(Color.r4(\.text))
                    .lineLimit(1)
                    .truncationMode(.tail)
                kindLine(task)
            }
            Spacer(minLength: 0)
        }
        .padding(.vertical, 12)
        .overlay(alignment: .bottom) {
            Rectangle().fill(Color.r4(\.line)).frame(height: 1)
        }
        .accessibilityElement(children: .combine)
    }

    /* the clock runs only while the row is on screen */
    @ViewBuilder
    private func kindLine(_ task: TaskLine) -> some View {
        if task.id == ChatBackgroundRules.wakeupTaskId, let due = model.wakeup {
            TimelineView(.periodic(from: .now, by: 60)) { context in
                kindText(wakesInLabel(dueMs: due, nowMs: ChatBackgroundRules.nowMs(context.date)))
            }
        } else {
            kindText(ChatBackgroundRules.kindWord(task.kind))
        }
    }

    private func kindText(_ text: String) -> some View {
        Text(text)
            .font(.r4(13))
            .foregroundStyle(Color.r4(\.muted))
    }
}
