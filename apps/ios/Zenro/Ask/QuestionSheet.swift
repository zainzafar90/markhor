/* Derived from Zeron (MIT, © 2026 Wing) */
import SwiftUI

/* S4: options, optional Other, then Answer or Skip */
struct QuestionSheet: View {
    @StateObject var viewModel: QuestionViewModel
    let close: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            switch viewModel.phase {
            case .loading:
                ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
            case .failed(let message):
                failure(message)
            case .ready(let detail):
                content(detail)
            }
        }
        .padding(.horizontal, 16)
        .padding(.top, 24)
        .padding(.bottom, 12)
        .background(Color.r4(\.ground).ignoresSafeArea())
        .task { await viewModel.load() }
    }

    private func content(_ detail: QuestionDetail) -> some View {
        VStack(alignment: .leading, spacing: 16) {
            AskHeader(agent: detail.agent, project: detail.projectName, chat: detail.chatTitle)
            ScrollView {
                VStack(alignment: .leading, spacing: 24) {
                    ForEach(detail.items, id: \.id) { item in
                        QuestionItemView(item: item, viewModel: viewModel)
                    }
                }
            }
            if let notice = viewModel.notice {
                Text(notice).font(.r4(14)).foregroundStyle(Color.r4(\.needsYou))
            }
            buttons(detail)
        }
    }

    private func buttons(_ detail: QuestionDetail) -> some View {
        HStack(spacing: 12) {
            Button("Skip") { closeAfter { await viewModel.skip(detail) } }
                .buttonStyle(R4ButtonStyle(kind: .secondary))
                .disabled(viewModel.busy)
            Button("Answer") { closeAfter { await viewModel.submit(detail) } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(!viewModel.complete(detail) || viewModel.busy)
        }
    }

    private func failure(_ message: String) -> some View {
        VStack(spacing: 16) {
            Text(message).font(.r4(15)).foregroundStyle(Color.r4(\.muted)).multilineTextAlignment(.center)
            Button("Close", action: close).buttonStyle(R4ButtonStyle(kind: .secondary))
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private func closeAfter(_ work: @escaping () async -> Bool) {
        Task {
            if await work() {
                close()
            }
        }
    }
}
