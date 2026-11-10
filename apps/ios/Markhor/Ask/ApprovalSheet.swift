import SwiftUI

struct ApprovalSheet: View {
    @StateObject var viewModel: ApprovalViewModel
    @ObservedObject var model: AppModel
    let close: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            switch viewModel.phase {
            case .loading:
                ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
            case .failed(let message):
                failure(message)
            case .ready(let detail):
                content(detail)
            }
            buttons
        }
        .padding(.horizontal, 16)
        .padding(.top, 24)
        .padding(.bottom, 12)
        .background(Color.r4(\.ground).ignoresSafeArea())
        .task { await viewModel.load() }
    }

    private func content(_ detail: ApprovalDetail) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            AskHeader(agent: detail.agent, project: detail.projectName, chat: detail.chatTitle)
            HStack(alignment: .firstTextBaseline) {
                Text(detail.toolName).font(.r4Mono(17, .semibold)).foregroundStyle(Color.r4(\.text))
                Spacer()
                Text("\(detail.summaryBytes) bytes").font(.r4Mono(12)).foregroundStyle(Color.r4(\.faint))
            }
            if let origin = detail.origin {
                Text("From \(origin)").font(.r4(13)).foregroundStyle(Color.r4(\.muted))
            }
            ApprovalSummaryView(text: detail.summary, reachedEnd: $viewModel.reachedEnd, overflows: $viewModel.overflows)
            ApprovalNotice(detail: detail, reachedEnd: viewModel.reachedEnd || !viewModel.overflows, connection: model.connection, error: viewModel.notice)
            Spacer(minLength: 0)
        }
    }

    private var buttons: some View {
        HStack(spacing: 12) {
            Button("Deny") { finish { await viewModel.deny() } }
                .buttonStyle(R4ButtonStyle(kind: .secondary))
                .disabled(viewModel.busy)
                .accessibilityIdentifier("approval-deny")
            primary
        }
        .padding(.top, 4)
    }

    @ViewBuilder
    private var primary: some View {
        switch viewModel.phase {
        case .ready(let detail) where detail.allowBlocked == .tooLong:
            EmptyView()
        case .ready(let detail):
            Button("Allow") { finish { await viewModel.decide(detail, allow: true) } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(!viewModel.allowEnabled(detail, connection: model.connection))
                .accessibilityIdentifier("approval-allow")
        case .failed:
            Button("Retry") { Task { await viewModel.retry() } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .accessibilityIdentifier("approval-retry")
        case .loading:
            Button("Allow") {}
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(true)
        }
    }

    private func failure(_ message: String) -> some View {
        VStack(spacing: 8) {
            Text("Could not load this approval").font(.r4(17, .semibold)).foregroundStyle(Color.r4(\.text))
            Text(message).font(.r4(15)).foregroundStyle(Color.r4(\.muted)).multilineTextAlignment(.center)
            if let notice = viewModel.notice {
                Text(notice).font(.r4(14)).foregroundStyle(Color.r4(\.needsYou))
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private func finish(_ work: @escaping () async -> Bool) {
        Task {
            if await work() {
                close()
            }
        }
    }
}
