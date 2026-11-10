import SwiftUI

struct UsageSheet: View {
    @ObservedObject var model: AppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("Usage").font(.r4(20, .semibold)).foregroundStyle(Color.r4(\.text))
            if let island = model.usage {
                if island.others.count > 0 {
                    UsageChart(limits: [island.primary] + island.others)
                }
                ForEach([island.primary] + island.others, id: \.key) { limit in
                    UsageLimitRow(limit: limit)
                }
                Text(observed(island)).font(.r4(12)).foregroundStyle(Color.r4(\.faint))
            } else {
                Text("No agent has reported usage yet.").font(.r4(15)).foregroundStyle(Color.r4(\.muted))
            }
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 16)
        .padding(.top, 28)
        .background(Color.r4(\.ground).ignoresSafeArea())
    }

    private func observed(_ island: UsageIsland) -> String {
        let age = ElapsedText.short(sinceMs: island.observedAtMs, nowMs: ElapsedText.now())

        return age == "now" ? "Updated just now" : "Updated \(age) ago"
    }
}
