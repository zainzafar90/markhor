import Foundation

@MainActor
final class PullRequestActionsModel: ObservableObject {
    enum Step: Equatable {
        case idle
        case writing
        case confirming
    }

    struct Writer {
        let comment: (_ head: String, _ text: String) async throws -> Void
        let approve: (_ head: String) async throws -> Void
    }

    @Published private(set) var step = Step.idle
    @Published private(set) var busy = false
    @Published private(set) var error: String?
    @Published var text = ""
    private let writer: Writer

    init(writer: Writer) {
        self.writer = writer
    }

    func start(_ next: Step) {
        step = next
        error = nil
    }

    func cancel() {
        start(.idle)
    }

    /* head is the sha of the detail on screen */
    func send(head: String) async -> Bool {
        let check = PullRequestWriteRules.checkComment(text)

        guard case .ready(let body) = check else {
            error = PullRequestWriteRules.problem(check)
            return false
        }

        return await run { try await self.writer.comment(head, body) }
    }

    func approve(head: String) async -> Bool {
        await run { try await self.writer.approve(head) }
    }

    private func run(_ call: () async throws -> Void) async -> Bool {
        guard !busy else {
            return false
        }

        busy = true
        error = nil
        defer { busy = false }

        do {
            try await call()
            step = .idle
            text = ""

            return true
        } catch {
            CoreLog.failed("pull-request-write", error)
            self.error = userMessage(for: error)

            return false
        }
    }
}
