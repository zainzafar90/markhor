import SwiftUI

extension PullRequestRow: Identifiable {
    public var id: UInt64 { number }
}

@MainActor
final class PullRequestDetailModel: ObservableObject {
    enum Phase: Equatable {
        case loading
        case loaded(PullRequestDetail)
        case failed(String)
    }

    @Published private(set) var phase = Phase.loading
    let actions: PullRequestActionsModel
    private let fetch: () async throws -> PullRequestDetail

    init(actions: PullRequestActionsModel, fetch: @escaping () async throws -> PullRequestDetail) {
        self.actions = actions
        self.fetch = fetch
    }

    /* one read when the sheet opens; no timer */
    func load() async {
        do {
            phase = .loaded(try await fetch())
        } catch {
            CoreLog.failed("pull-request-detail", error)
            phase = .failed(userMessage(for: error))
        }
    }
}

struct PullRequestDetailView: View {
    let row: PullRequestRow
    @StateObject var model: PullRequestDetailModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 12) {
                Text(row.title).font(.r4(20, .semibold)).foregroundStyle(Color.r4(\.text))
                Text(PullRequestText.byline(row)).font(.r4(13)).foregroundStyle(Color.r4(\.muted))
                content
                Button("Open in browser", action: openInBrowser).font(.r4(16, .medium))
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(20)
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .presentationDetents([.medium, .large])
        .task { await model.load() }
    }

    @ViewBuilder
    private var content: some View {
        switch model.phase {
        case .loading:
            Text("Loading details").font(.r4(15)).foregroundStyle(Color.r4(\.muted))
        case .failed(let message):
            Text(message).font(.r4(15)).foregroundStyle(Color.r4(\.failed))
        case .loaded(let detail):
            VStack(alignment: .leading, spacing: 0) {
                ForEach(PullRequestText.facts(detail), id: \.0) { fact in
                    RowDivider()
                    HStack(alignment: .firstTextBaseline) {
                        Text(fact.0).foregroundStyle(Color.r4(\.muted))
                        Spacer(minLength: 12)
                        Text(fact.1).foregroundStyle(Color.r4(\.text)).multilineTextAlignment(.trailing)
                    }
                    .font(.r4(15))
                    .padding(.vertical, 12)
                }
                RowDivider()
                if PullRequestWriteRules.canWrite(detail.state) {
                    PullRequestActionsView(model: model.actions, head: detail.headSha) { await model.load() }
                }
            }
        }
    }

    private func openInBrowser() {
        guard let url = PullRequestText.link(row.url) else {
            CoreLog.failed("pull-request-open", URLError(.badURL))
            return
        }

        openURL(url)
    }
}
