import SwiftUI

struct PullRequestListView: View {
    @StateObject var model: PullRequestListModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            header
            ScrollView {
                content.frame(maxWidth: .infinity, alignment: .leading)
            }
            .refreshable { await model.load() }
        }
        .padding(.horizontal, 12)
        .padding(.top, 16)
        .background(Color.r4(\.ground).ignoresSafeArea())
        .toolbar(.hidden, for: .navigationBar)
        .task { await model.load() }
    }

    private var header: some View {
        HStack {
            Button {
                dismiss()
            } label: {
                Image.lucide(.arrowLeft).resizable().frame(width: 18, height: 18).frame(width: 44, height: 44)
            }
            .accessibilityLabel("Back")
            VStack(alignment: .leading, spacing: 2) {
                Text("Pull requests").font(.r4(20, .semibold))
                Text(model.projectName).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).lineLimit(1)
            }
            Spacer()
        }
        .foregroundStyle(Color.r4(\.text))
    }

    @ViewBuilder
    private var content: some View {
        switch model.phase {
        case .loading:
            note("Loading pull requests")
        case .failed(let message):
            note(message).foregroundStyle(Color.r4(\.failed))
        case .loaded(let list) where list.rows.isEmpty:
            note("No open pull requests in \(list.repo).")
        case .loaded(let list):
            LazyVStack(spacing: 0) {
                RowDivider()
                ForEach(list.rows, id: \.number) { row in
                    PullRequestRowView(row: row) { open(row) }
                    RowDivider()
                }
                if list.nextCursor != nil {
                    moreFooter
                }
            }
        }
    }

    @ViewBuilder
    private var moreFooter: some View {
        if let failure = model.moreFailure {
            Button {
                Task { await model.loadMore() }
            } label: {
                note("\(failure) Tap to try again.").foregroundStyle(Color.r4(\.failed))
            }
            .buttonStyle(.plain)
        } else {
            note("Loading more").task { await model.loadMore() }
        }
    }

    private func note(_ text: String) -> some View {
        Text(text)
            .font(.r4(15))
            .foregroundStyle(Color.r4(\.muted))
            .padding(.vertical, 14)
            .accessibilityIdentifier("pull-requests-note")
    }

    private func open(_ row: PullRequestRow) {
        guard let url = PullRequestText.link(row.url) else {
            CoreLog.failed("pull-request-open", URLError(.badURL))
            return
        }

        openURL(url)
    }
}

struct PullRequestRowView: View {
    let row: PullRequestRow
    let open: () -> Void

    var body: some View {
        Button(action: open) {
            VStack(alignment: .leading, spacing: 4) {
                Text(row.title).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text)).lineLimit(2)
                Text(detail).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).lineLimit(1)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.vertical, 14)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("pull-request-\(row.number)")
    }

    private var detail: String {
        [PullRequestText.byline(row), PullRequestText.state(row.state), PullRequestText.checks(row.checks), PullRequestText.stack(row.stack)]
            .compactMap { $0 }
            .joined(separator: " \u{00B7} ")
    }
}
