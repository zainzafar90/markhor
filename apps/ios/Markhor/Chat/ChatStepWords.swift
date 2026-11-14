import Foundation

enum ChatStepKind: Equatable {
    case command, read, edit, other

    init(toolName: String) {
        switch toolName.lowercased() {
        case "bash", "shell", "commandexecution", "exec_command", "local_shell": self = .command
        case "read", "view", "ls", "list": self = .read
        case "edit", "write", "multiedit", "notebookedit", "filechange", "apply_patch", "patch": self = .edit
        default: self = .other
        }
    }
}

enum ChatStepIcon: Equatable {
    case terminal, read, edit, mixed, reasoning

    var symbol: String {
        switch self {
        case .terminal: "terminal"
        case .read: "eye"
        case .edit: "pencil"
        case .mixed: "list.bullet"
        case .reasoning: "brain"
        }
    }

    /* one kind of step keeps its icon; anything else is a list */
    static func of(_ items: [ToolLine]) -> ChatStepIcon {
        let kinds = Set(items.map { ChatStepKind(toolName: $0.name) })

        guard kinds.count == 1, let kind = kinds.first else {
            return .mixed
        }

        switch kind {
        case .command: return .terminal
        case .read: return .read
        case .edit: return .edit
        case .other: return .mixed
        }
    }
}

/* a step in words: "Read features.png", "Running cargo test" */
enum ChatStepWords {
    static func words(_ tool: ToolLine) -> String {
        let target = shortTarget(tool.summary)
        let running = tool.status == .running

        switch ChatStepKind(toolName: tool.name) {
        case .command: return phrase(running ? "Running" : "Ran", target, or: "a command")
        case .read: return phrase(running ? "Reading" : "Read", target, or: "a file")
        case .edit: return phrase(running ? "Editing" : "Edited", target, or: "a file")
        case .other: return phrase(running ? "Using" : "Used", tool.name, target)
        }
    }

    private static func phrase(_ verb: String, _ object: String, _ detail: String = "", or fallback: String = "") -> String {
        let named = [object, detail].filter { !$0.isEmpty }.joined(separator: " ")

        return "\(verb) \(named.isEmpty ? fallback : named)"
    }

    /* a path shows its file name only */
    private static func shortTarget(_ summary: String) -> String {
        guard summary.contains("/"), !summary.contains(" ") else {
            return summary
        }

        return (summary as NSString).lastPathComponent
    }
}
