import Foundation

enum DiffBranchStep: Equatable {
    case switchTo(String)
    case create(String)

    var branch: String {
        switch self {
        case .switchTo(let name), .create(let name): name
        }
    }
}

enum DiffBranchRules {
    static func notice(_ outcome: GitOutcome, step: DiffBranchStep) -> String {
        switch (outcome, step) {
        case (.needsConfirm(let question), _): question
        case (.nothing, _): "Already on \(step.branch)."
        case (.done, .create): "Created \(step.branch)."
        case (.done, .switchTo): "Switched to \(step.branch)."
        }
    }

    static func query(_ text: String) -> String? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)

        return trimmed.isEmpty ? nil : trimmed
    }

    static func shown(fetched: String?, view: String?) -> String? {
        fetched ?? view
    }

    static func canCreate(_ name: String, busy: Bool) -> Bool {
        !busy && !name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }
}

@MainActor
final class DiffBranchModel: ObservableObject {
    @Published var newName = ""
    @Published var search = ""
    @Published private(set) var capped = false
    @Published private(set) var isOpen = false
    @Published private(set) var busy = false
    @Published private(set) var changing = false
    @Published private(set) var names: [String] = []
    @Published private(set) var current: String?
    @Published private(set) var notice: String?
    @Published private(set) var problem: String?
    private let list: (String?) async throws -> BranchChoices
    private let change: (DiffBranchStep) async throws -> GitOutcome
    private let idle: () -> Bool
    private let changed: () async -> Void

    init(
        list: @escaping (String?) async throws -> BranchChoices,
        change: @escaping (DiffBranchStep) async throws -> GitOutcome,
        idle: @escaping () -> Bool,
        changed: @escaping () async -> Void
    ) {
        self.list = list
        self.change = change
        self.idle = idle
        self.changed = changed
    }

    func toggle() async {
        guard !busy else {
            return
        }

        isOpen.toggle()
        problem = nil

        if isOpen {
            search = ""
            await fetch(nil)
        }
    }

    func submitSearch() async {
        guard !busy else {
            return
        }

        await fetch(DiffBranchRules.query(search))
    }

    func run(_ step: DiffBranchStep) async {
        guard !busy else {
            return
        }

        guard idle() else {
            problem = "Finish the commit or push first."
            return
        }

        busy = true
        changing = true
        notice = nil
        problem = nil
        defer { busy = false }

        do {
            notice = DiffBranchRules.notice(try await change(step), step: step)
            isOpen = false
            newName = ""
            current = nil
        } catch is CancellationError {
            changing = false
            return
        } catch {
            problem = Self.message(error)
            changing = false
            return
        }

        await changed()
        changing = false
    }

    func invalidate() {
        current = nil
    }

    private func fetch(_ query: String?) async {
        busy = true
        problem = nil
        defer { busy = false }

        do {
            let choices = try await list(query)

            names = choices.branches
            current = choices.current

            if query == nil {
                capped = choices.truncated
            }
        } catch is CancellationError {
            return
        } catch {
            problem = Self.message(error)
        }
    }

    private static func message(_ error: Error) -> String {
        guard let core = error as? CoreError else {
            NSLog("Diff: branch call failed: %@", String(describing: type(of: error)))
            return "The branch change could not be sent."
        }

        NSLog("Diff: branch call failed: %@", core.logCode)

        return core.userMessage
    }
}
