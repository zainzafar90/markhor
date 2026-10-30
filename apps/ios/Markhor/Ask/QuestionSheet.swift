/* Derived from Zeron (MIT, © 2026 Wing) */
import SwiftUI

struct QuestionSheet: View {
    @StateObject var viewModel: QuestionViewModel
    let close: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            switch viewModel.phase {
            case .loading:
                ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
            case .failed(let message):
                failure(message)
            case .ready(let detail):
                content(detail)
            }
            if let notice = viewModel.notice {
                Text(notice).font(.r4(14)).foregroundStyle(Color.r4(\.needsYou))
            }
            buttons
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
        }
    }

    private var buttons: some View {
        HStack(spacing: 12) {
            Button("Skip") { closeAfter { await viewModel.skip() } }
                .buttonStyle(R4ButtonStyle(kind: .secondary))
                .disabled(viewModel.busy)
                .accessibilityIdentifier("question-skip")
            primary
        }
    }

    @ViewBuilder
    private var primary: some View {
        switch viewModel.phase {
        case .ready(let detail):
            Button("Answer") { closeAfter { await viewModel.submit(detail) } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(!viewModel.complete(detail) || viewModel.busy)
        case .failed:
            Button("Retry") { Task { await viewModel.retry() } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
        case .loading:
            Button("Answer") {}
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(true)
        }
    }

    private func failure(_ message: String) -> some View {
        VStack(spacing: 8) {
            Text("Could not load this question").font(.r4(17, .semibold)).foregroundStyle(Color.r4(\.text))
            Text(message).font(.r4(15)).foregroundStyle(Color.r4(\.muted)).multilineTextAlignment(.center)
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
