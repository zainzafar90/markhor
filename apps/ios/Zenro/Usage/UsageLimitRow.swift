import SwiftUI

/* label, percent, flat bar, reset */
struct UsageLimitRow: View {
    let limit: UsageLimit

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 8) {
                AgentMark(agent: limit.agent, size: 16)
                Text(limit.label).font(.r4(15, .medium)).foregroundStyle(Color.r4(\.text))
                Spacer()
                Text("\(limit.percent)%").font(.r4Mono(15, .medium)).foregroundStyle(tone)
            }
            bar
            Text("Resets in \(limit.resetText)").font(.r4Mono(12)).foregroundStyle(Color.r4(\.faint))
        }
        .padding(14)
        .r4Panel()
        .accessibilityElement(children: .combine)
    }

    private var bar: some View {
        GeometryReader { proxy in
            ZStack(alignment: .leading) {
                Rectangle().fill(Color.r4(\.strongLine))
                Rectangle().fill(tone).frame(width: proxy.size.width * min(CGFloat(limit.percent), 100) / 100)
            }
        }
        .frame(height: 4)
        .clipShape(RoundedRectangle(cornerRadius: 2))
    }

    private var tone: Color {
        switch limit.level {
        case .ok: .r4(\.working)
        case .warning: .r4(\.needsYou)
        case .critical: .r4(\.failed)
        }
    }
}
