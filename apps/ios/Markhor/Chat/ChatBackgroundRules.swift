import Foundation

/* words and marks for a chat's running background tasks */
enum ChatBackgroundRules {
    static let lineKey = "background-tasks"

    static func lineText(count: Int) -> String {
        count == 1 ? "1 running task" : "\(count) running tasks"
    }

    static let wakeupTaskId = "scheduled-wakeup"

    static func nowMs(_ date: Date = Date()) -> UInt64 {
        UInt64(max(date.timeIntervalSince1970, 0) * 1000)
    }

    /* running tasks and the wake-up, on one line */
    static func lineText(running: Int, wakeup: UInt64?, now: UInt64) -> String? {
        let parts = [running > 0 ? lineText(count: running) : nil, wakeup.map { wakesInLabel(dueMs: $0, nowMs: now) }].compactMap { $0 }

        return parts.isEmpty ? nil : parts.joined(separator: " \u{00B7} ")
    }

    /* nil when every running task is listed */
    static func unlistedText(total: Int, listed: Int) -> String? {
        let hidden = total - listed

        guard hidden > 0 else {
            return nil
        }

        return hidden == 1 ? "1 more task is not listed" : "\(hidden) more tasks are not listed"
    }

    static func kindWord(_ kind: TaskKind) -> String {
        switch kind {
        case .command: "Command"
        case .agent: "Agent"
        }
    }

    static func symbol(_ kind: TaskKind) -> String {
        switch kind {
        case .command: ChatStepIcon.terminal.symbol
        case .agent: "diamond"
        }
    }

    /* a resting chat with tasks still running reads as working */
    static func markStatus(_ status: CardStatus, tasks: Int) -> CardStatus {
        guard tasks > 0 else {
            return status
        }

        switch status {
        case .idle, .done: return .working
        default: return status
        }
    }
}
