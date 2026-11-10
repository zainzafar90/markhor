import Charts
import SwiftUI

struct UsageChart: View {
    let limits: [UsageLimit]

    var body: some View {
        Chart(limits, id: \.key) { limit in
            BarMark(
                x: .value("Used", min(limit.percent, 100)),
                y: .value("Limit", limit.label)
            )
            .foregroundStyle(tone(limit))
            .cornerRadius(2)
        }
        .chartXScale(domain: 0...100)
        .chartXAxis {
            AxisMarks(values: [0, 50, 100]) { value in
                AxisGridLine().foregroundStyle(Color.r4(\.strongLine))
                AxisValueLabel { Text("\(value.as(Int.self) ?? 0)%").font(.r4Mono(11)).foregroundStyle(Color.r4(\.faint)) }
            }
        }
        .chartYAxis {
            AxisMarks { _ in
                AxisValueLabel().font(.r4(12)).foregroundStyle(Color.r4(\.muted))
            }
        }
        .frame(height: CGFloat(limits.count) * 28 + 24)
        .accessibilityLabel("Usage by limit")
    }

    private func tone(_ limit: UsageLimit) -> Color {
        switch limit.level {
        case .ok: .r4(\.working)
        case .warning: .r4(\.needsYou)
        case .critical: .r4(\.failed)
        }
    }
}
