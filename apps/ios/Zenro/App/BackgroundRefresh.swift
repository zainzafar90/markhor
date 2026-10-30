import BackgroundTasks

/* S13: iOS decides when this runs, often 15 to 60 minutes after the request */
enum BackgroundRefresh {
    static let identifier = "local.zenro.mobile.refresh"
    static let earliest: TimeInterval = 15 * 60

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

    private static func run(_ task: BGAppRefreshTask) {
        schedule()

        let work = Task {
            task.setTaskCompleted(success: await check())
        }

        task.expirationHandler = { work.cancel() }
    }

    /* its own client: no stream, no cache paint, gone when the run ends */
    private static func check() async -> Bool {
        do {
            let client = try ClientFactory.make(.current, listener: CoreListener())
            let alerts = try await client.backgroundCheck()

            await AttentionNotices.post(alerts)

            return true
        } catch {
            CoreLog.failed("refresh-check", error)

            return false
        }
    }
}
