import Foundation

@MainActor
final class ScheduleListModel: ObservableObject {
    enum Phase: Equatable {
        case loading
        case loaded([ScheduleRow])
        case failed(String)
    }

    @Published private(set) var phase = Phase.loading
    private let model: AppModel
    private let serverId: String
    private var generation = 0

    init(model: AppModel, serverId: String) {
        self.model = model
        self.serverId = serverId
    }

    /* one read on open and one per pull-to-refresh; no timer */
    func load() async {
        generation += 1

        let mine = generation

        do {
            let ticket = model.ticket(for: serverId)
            let client = try model.client(for: serverId, ticket: ticket)
            let rows = try await client.schedules(ticket: ticket)

            if mine == generation {
                phase = .loaded(rows)
            }
        } catch {
            guard mine == generation else {
                return
            }

            CoreLog.failed("schedules", error)
            phase = .failed(userMessage(for: error))
        }
    }
}
