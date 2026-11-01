import BackgroundTasks
import UIKit

/* iOS decides when this runs */
enum BackgroundRefresh {
    enum Outcome {
        case done
        case unpaired
        case failed
    }

    static let identifier = "local.markhor.mobile.refresh"
    static let earliest: TimeInterval = 15 * 60

    /* unpaired phones request no more wakeups */
    static func shouldReschedule(after outcome: Outcome, foreground: Bool = false) -> Bool {
        outcome != .unpaired && !foreground
    }

    static func register() {
        BGTaskScheduler.shared.register(forTaskWithIdentifier: identifier, using: nil) { task in
            guard let task = task as? BGAppRefreshTask else {
                return
            }

            run(task)
        }
    }

    static func schedule() {
        let request = BGAppRefreshTaskRequest(identifier: identifier)

        request.earliestBeginDate = Date(timeIntervalSinceNow: earliest)

        do {
            try BGTaskScheduler.shared.submit(request)
        } catch {
            CoreLog.failed("refresh-schedule", error)
        }
    }

    /* the foreground owns the connection */
    static func cancel() {
        BGTaskScheduler.shared.cancel(taskRequestWithIdentifier: identifier)
    }

    private static func run(_ task: BGAppRefreshTask) {
        let work = Task {
            let outcome = await check()
            let foreground = await MainActor.run { UIApplication.shared.applicationState == .active }

            if shouldReschedule(after: outcome, foreground: foreground) {
                schedule()
            }

            task.setTaskCompleted(success: outcome == .done)
        }

        task.expirationHandler = { work.cancel() }
    }

    /* own fleet: no stream, no cache paint */
    private static func check() async -> Outcome {
        do {
            let fleet = try ClientFactory.make(.current, listener: CoreListener())
            let servers = fleet.servers().map(\.id)

            guard !servers.isEmpty else {
                AttentionNotices.clearAll()

                return .unpaired
            }

            let answered = await withTaskGroup(of: Bool.self) { group in
                for server in servers {
                    group.addTask { await check(server, on: fleet) }
                }

                return await group.reduce(false) { $0 || $1 }
            }

            return answered ? .done : .failed
        } catch {
            CoreLog.failed("refresh-check", error)

            return .failed
        }
    }

    /* each server tells as soon as it answers */
    private static func check(_ server: String, on fleet: MarkhorFleet) async -> Bool {
        do {
            await tell(try await fleet.backgroundCheckServer(serverId: server), through: fleet)

            return true
        } catch {
            CoreLog.failed("refresh-check", error)

            return false
        }
    }

    /* told only once iOS took the notice */
    static func tell(_ alerts: [AttentionAlert], through fleet: MarkhorFleet) async {
        let accepted = await AttentionNotices.post(alerts)

        for (pairing, group) in Dictionary(grouping: accepted, by: \.pairingId) {
            if !fleet.confirmTold(pairingId: pairing, keys: group.map(\.key)) {
                AttentionNotices.remove(group)
            }
        }
    }
}
