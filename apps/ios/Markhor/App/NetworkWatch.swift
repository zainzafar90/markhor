import Foundation
import Network

/* a new route strands the open stream */
@MainActor
final class NetworkWatch {
    private let monitor = NWPathMonitor()
    private let onChange: () -> Void
    private var route: String?
    private var started = false

    init(onChange: @escaping () -> Void) {
        self.onChange = onChange
        monitor.pathUpdateHandler = { [weak self] path in
            MainActor.assumeIsolated { self?.note(path) }
        }
        monitor.start(queue: .main)
    }

    deinit {
        monitor.cancel()
    }

    private func note(_ path: NWPath) {
        let next = path.status == .satisfied
            ? path.availableInterfaces.map(\.name).sorted().joined(separator: ",")
            : nil

        if started, let next, next != route {
            onChange()
        }

        route = next
        started = true
    }
}
