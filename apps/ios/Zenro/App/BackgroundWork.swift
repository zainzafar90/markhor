import UIKit

/* a send in flight finishes after the app is backgrounded (A5) */
@MainActor
enum BackgroundWork {
    private final class Ticket: @unchecked Sendable {
        var id = UIBackgroundTaskIdentifier.invalid
    }

    static func run<T>(_ name: String, _ work: () async throws -> T) async rethrows -> T {
        let ticket = Ticket()

        ticket.id = UIApplication.shared.beginBackgroundTask(withName: name) {
            UIApplication.shared.endBackgroundTask(ticket.id)
        }
        defer { UIApplication.shared.endBackgroundTask(ticket.id) }

        return try await work()
    }
}
