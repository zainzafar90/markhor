import Foundation

enum DiffGitStep: Equatable {
    case commit(String)
    case push

    var name: String {
        switch self {
        case .commit: "commit"
        case .push: "push"
        }
    }
}

enum DiffGitResult: Equatable {
    case notice(String)
    case ask(String)

    static func of(_ outcome: GitOutcome, step: DiffGitStep) -> DiffGitResult {
        switch (outcome, step) {
        case (.needsConfirm(let question), _): .ask(question)
        case (.done, .commit): .notice("Committed.")
        case (.done, .push): .notice("Pushed.")
        case (.nothing, .commit): .notice("Nothing to commit.")
        case (.nothing, .push): .notice("Nothing to push.")
        }
    }
}

/* commit and push run only on a tap */
@MainActor
final class DiffGitModel: ObservableObject {
    @Published var message = ""
    @Published private(set) var busy = false
    @Published private(set) var locked = false
    @Published private(set) var notice: String?
    @Published private(set) var problem: String?
    @Published private(set) var question: String?
    private var asked: DiffGitStep?
    private let commitAll: (String, GitAnswer) async throws -> GitOutcome
    private let push: (GitAnswer) async throws -> GitOutcome
    private let changed: () async -> Void

    init(
        commitAll: @escaping (String, GitAnswer) async throws -> GitOutcome,
        push: @escaping (GitAnswer) async throws -> GitOutcome,
        changed: @escaping () async -> Void
    ) {
        self.commitAll = commitAll
        self.push = push
        self.changed = changed
    }

    var canCommit: Bool {
        !busy && !locked && !message.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    func commit() async {
        guard canCommit else {
            return
        }

        await attempt(.commit(message), answer: .ask)
    }

    func pushBranch() async {
        guard !busy, !locked else {
            return
        }

        await attempt(.push, answer: .ask)
    }

    /* dismissal clears asked; read it first */
    func choose(_ choice: GitAnswer) {
        guard let step = asked else {
            return
        }

        Task { await answer(step, choice) }
    }

    func answer(_ step: DiffGitStep, _ choice: GitAnswer) async {
        guard !busy, !locked else {
            return
        }

        question = nil
        await attempt(step, answer: choice)
    }

    func setLocked(_ on: Bool) {
        locked = on

        if on {
            dismissQuestion()
        }
    }

    func dismissQuestion() {
        question = nil
        asked = nil
    }

    private func attempt(_ step: DiffGitStep, answer: GitAnswer) async {
        busy = true
        notice = nil
        problem = nil
        asked = nil
        defer { busy = false }

        do {
            let outcome = try await send(step, answer)

            switch DiffGitResult.of(outcome, step: step) {
            case .ask(let text):
                asked = step
                question = text
            case .notice(let text):
                notice = text

                if case .commit = step, outcome == .done {
                    message = ""
                }
            }
        } catch is CancellationError {
            return
        } catch {
            problem = Self.message(error, step: step.name)
        }

        if case .commit = step, problem == nil, question == nil {
            await changed()
        }
    }

    private func send(_ step: DiffGitStep, _ answer: GitAnswer) async throws -> GitOutcome {
        switch step {
        case .commit(let text): try await commitAll(text, answer)
        case .push: try await push(answer)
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
