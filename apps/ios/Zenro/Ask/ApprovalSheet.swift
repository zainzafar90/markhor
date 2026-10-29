import SwiftUI

/* S3: read the whole command, then Allow; Deny is always one tap */
struct ApprovalSheet: View {
    @StateObject var viewModel: ApprovalViewModel
    @ObservedObject var model: AppModel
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

    private func content(_ detail: ApprovalDetail) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            AskHeader(agent: detail.agent, project: detail.projectName, chat: detail.chatTitle)
            HStack(alignment: .firstTextBaseline) {
                Text(detail.toolName).font(.r4Mono(17, .semibold)).foregroundStyle(Color.r4(\.text))
                Spacer()
                Text("\(detail.summaryBytes) bytes").font(.r4Mono(12)).foregroundStyle(Color.r4(\.faint))
            }
            ApprovalSummaryView(text: detail.summary, reachedEnd: $viewModel.reachedEnd)
            ApprovalNotice(detail: detail, reachedEnd: viewModel.reachedEnd, connection: model.connection, error: viewModel.notice)
            Spacer(minLength: 0)
            buttons(detail)
        }
    }

    private func buttons(_ detail: ApprovalDetail) -> some View {
        HStack(spacing: 12) {
            Button("Deny") { decide(detail, allow: false) }
                .buttonStyle(R4ButtonStyle(kind: .secondary))
                .accessibilityIdentifier("approval-deny")

            if detail.allowBlocked != .tooLong {
                Button("Allow") { decide(detail, allow: true) }
                    .buttonStyle(R4ButtonStyle(kind: .primary))
                    .disabled(!viewModel.allowEnabled(detail, connection: model.connection))
                    .accessibilityIdentifier("approval-allow")
            }
        }
        .padding(.top, 4)
    }

    private func failure(_ message: String) -> some View {
        VStack(spacing: 16) {
            Text(message).font(.r4(15)).foregroundStyle(Color.r4(\.muted)).multilineTextAlignment(.center)
            Button("Close", action: close).buttonStyle(R4ButtonStyle(kind: .secondary))
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private func decide(_ detail: ApprovalDetail, allow: Bool) {
        Task {
            if await viewModel.decide(detail, allow: allow) {
                close()
            }
        }
    }
}
