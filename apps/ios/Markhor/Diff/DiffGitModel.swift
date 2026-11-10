import Foundation

/* commit and push run only on a tap */
@MainActor
final class DiffGitModel: ObservableObject {
    @Published var message = ""
    @Published private(set) var busy = false
    @Published private(set) var notice: String?
    @Published private(set) var problem: String?
    private let commitAll: (String) async throws -> Bool
    private let push: () async throws -> Bool
    private let changed: () async -> Void

    init(
        commitAll: @escaping (String) async throws -> Bool,
        push: @escaping () async throws -> Bool,
        changed: @escaping () async -> Void
    ) {
        self.commitAll = commitAll
        self.push = push
        self.changed = changed
    }

    var canCommit: Bool {
        !busy && !message.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    func commit() async {
        guard canCommit else {
            return
        }

        let text = message

        await run("commit") {
            let done = try await self.commitAll(text)

            if done {
                self.message = ""
            }

            return done ? "Committed." : "Nothing to commit."
        }

        await changed()
    }

    func pushBranch() async {
        guard !busy else {
            return
        }

        await run("push") { try await self.push() ? "Pushed." : "Nothing to push." }
    }

    private func run(_ step: String, _ work: () async throws -> String) async {
        busy = true
        notice = nil
        problem = nil
        defer { busy = false }

        do {
            notice = try await work()
        } catch is CancellationError {
            return
        } catch {
            problem = Self.message(error, step: step)
        }
    }

    private static func message(_ error: Error, step: String) -> String {
        guard let core = error as? CoreError else {
            NSLog("Diff: %@ failed: %@", step, String(describing: type(of: error)))
            return "The \(step) could not be sent."
        }

        NSLog("Diff: %@ failed: %@", step, core.logCode)

        return core.userMessage
    }
}
