import Foundation

/* fetches on open and on pull-to-refresh only */
@MainActor
final class DiffModel: ObservableObject {
    enum Phase {
        case loading
        case failed(String)
        case ready(DiffView)
    }

    @Published private(set) var phase = Phase.loading
    @Published private(set) var problem: String?
    private let fetch: () async throws -> DiffView
    private var generation = 0

    init(fetch: @escaping () async throws -> DiffView) {
        self.fetch = fetch
    }

    func load() async {
        generation += 1

        let mine = generation

        do {
            let view = try await fetch()

            guard mine == generation else {
                return
            }

            phase = .ready(view)
            problem = nil
        } catch is CancellationError {
            return
        } catch {
            guard mine == generation else {
                return
            }

            let message = Self.message(error)

            if case .ready = phase {
                problem = message
            } else {
                phase = .failed(message)
            }
        }
    }

    func file(_ path: String) -> DiffFileView? {
        guard case .ready(let view) = phase else {
            return nil
        }

        return view.files.first { $0.path == path }
    }

    private static func message(_ error: Error) -> String {
        guard let core = error as? CoreError else {
            NSLog("Diff: load failed: %@", String(describing: type(of: error)))
            return "The changes could not be loaded."
        }

        NSLog("Diff: load failed: %@", core.logCode)

        return core.userMessage
    }
}
