import Foundation

@MainActor
final class ScheduleListModel: ObservableObject {
    enum Phase: Equatable {
        case loading
        case loaded([ScheduleRow])
        case failed(String)
    }

    @Published private(set) var phase = Phase.loading
    @Published private(set) var notice: String?
    @Published private(set) var switching = false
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

    /* server value is the only truth: the list reloads after any failure */
    func setEnabled(_ row: ScheduleRow, _ enabled: Bool) async {
        guard !switching else {
            return
        }

        switching = true
        notice = nil

        do {
            let ticket = model.ticket(for: serverId)
            let client = try model.client(for: serverId, ticket: ticket)
            let updated = try await client.setScheduleEnabled(taskId: row.taskId, enabled: enabled, expectedVersion: row.version, ticket: ticket)

            if case .loaded(let rows) = phase {
                phase = .loaded(rows.map { $0.taskId == updated.taskId ? updated : $0 })
            }
        } catch {
            CoreLog.failed("schedule switch", error)
            notice = userMessage(for: error)
            await load()
        }

        switching = false
    }
}
