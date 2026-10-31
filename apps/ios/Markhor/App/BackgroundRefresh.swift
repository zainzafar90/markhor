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

    /* own client: no stream, no cache paint */
    private static func check() async -> Outcome {
        do {
            let client = try ClientFactory.make(.current, listener: CoreListener())
            let alerts = try await client.backgroundCheck()

            await tell(alerts, through: client)

            return .done
        } catch {
            CoreLog.failed("refresh-check", error)

            if case .Unpaired? = error as? CoreError {
                AttentionNotices.clearAll()

                return .unpaired
            }

            return .failed
        }
    }

    /* told only once iOS took the notice */
    static func tell(_ alerts: [AttentionAlert], through client: MarkhorClient) async {
        let accepted = await AttentionNotices.post(alerts)

        guard let pairing = accepted.first?.pairingId else {
            return
        }

        if !client.confirmTold(pairingId: pairing, keys: accepted.map(\.key)) {
            AttentionNotices.remove(accepted)
        }
    }
}
