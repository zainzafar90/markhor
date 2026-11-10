import Foundation

@MainActor
final class PullRequestListModel: ObservableObject {
    enum Phase: Equatable {
        case loading
        case loaded(PullRequestList)
        case failed(String)
    }

    @Published private(set) var phase = Phase.loading
    @Published private(set) var moreFailure: String?
    private let model: AppModel
    private let serverId: String
    private let ticket: String?
    private let projectId: String
    private var generation = 0
    private var loadingMore = false
    @Published private(set) var refreshing = false

    let projectName: String

    init(model: AppModel, serverId: String, ticket: String?, projectId: String, projectName: String) {
        self.model = model
        self.serverId = serverId
        self.ticket = ticket
        self.projectId = projectId
        self.projectName = projectName
    }

    /* one read on open and one per pull-to-refresh; no timer */
    func load() async {
        generation += 1
        refreshing = true

        let mine = generation

        defer {
            if mine == generation {
                refreshing = false
            }
        }

        do {
            let client = try model.client(for: serverId, ticket: ticket)
            let list = try await client.pullRequests(projectId: projectId, cursor: nil, ticket: ticket)

            guard mine == generation else {
                return
            }

            moreFailure = nil
            phase = .loaded(list)
        } catch {
            guard mine == generation else {
                return
            }

            CoreLog.failed("pull-requests", error)
            phase = .failed(userMessage(for: error))
        }
    }

    func detailModel(for row: PullRequestRow) -> PullRequestDetailModel {
        let number = row.number

        return PullRequestDetailModel(actions: PullRequestActionsModel(writer: writer(number)), fetch: { [model, serverId, ticket, projectId] in
            let client = try model.client(for: serverId, ticket: ticket)

            return try await client.pullRequestDetail(projectId: projectId, number: number, ticket: ticket)
        })
    }

    private func writer(_ number: UInt64) -> PullRequestActionsModel.Writer {
        PullRequestActionsModel.Writer(
            comment: { [model, serverId, ticket, projectId] head, text in
                let client = try model.client(for: serverId, ticket: ticket)

                try await client.pullRequestComment(projectId: projectId, number: number, head: head, text: text, ticket: ticket)
            },
            approve: { [model, serverId, ticket, projectId] head in
                let client = try model.client(for: serverId, ticket: ticket)

                try await client.pullRequestApprove(projectId: projectId, number: number, head: head, ticket: ticket)
            }
        )
    }

    /* called when the end shows; one page per call, no timer */
    func loadMore() async {
        guard case .loaded(let list) = phase, let cursor = list.nextCursor, !loadingMore, !refreshing else {
            return
        }

        loadingMore = true
        defer { loadingMore = false }

        let mine = generation

        do {
            let client = try model.client(for: serverId, ticket: ticket)
            let next = try await client.pullRequests(projectId: projectId, cursor: cursor, ticket: ticket)

            guard mine == generation else {
                return
            }

            moreFailure = nil
            phase = .loaded(PullRequestList(repo: list.repo, rows: PullRequestListMerge.rows(list.rows, next.rows), nextCursor: next.nextCursor))
        } catch {
            guard mine == generation else {
                return
            }

            CoreLog.failed("pull-requests-more", error)
            moreFailure = userMessage(for: error)
        }
    }
}

struct PullRequestTarget: Hashable, Identifiable {
    let serverId: String
    let projectId: String
    let name: String

    var id: String { "\(serverId)/\(projectId)" }
}
