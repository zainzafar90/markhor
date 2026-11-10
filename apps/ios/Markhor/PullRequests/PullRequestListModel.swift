import Foundation

@MainActor
final class PullRequestListModel: ObservableObject {
    enum Phase: Equatable {
        case loading
        case loaded(PullRequestList)
        case failed(String)
    }

    @Published private(set) var phase = Phase.loading
    private let model: AppModel
    private let serverId: String
    private let ticket: String?
    private let projectId: String
    private var generation = 0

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

        let mine = generation

        do {
            let client = try model.client(for: serverId, ticket: ticket)
            let list = try await client.pullRequests(projectId: projectId, ticket: ticket)

            guard mine == generation else {
                return
            }

            phase = .loaded(list)
        } catch {
            guard mine == generation else {
                return
            }

            CoreLog.failed("pull-requests", error)
            phase = .failed(userMessage(for: error))
        }
    }
}

struct PullRequestTarget: Hashable, Identifiable {
    let serverId: String
    let projectId: String
    let name: String

    var id: String { "\(serverId)/\(projectId)" }
}
