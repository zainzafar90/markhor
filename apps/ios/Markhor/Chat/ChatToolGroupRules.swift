import Foundation

struct ChatToolGroupSummary: Equatable {
    let heading: String
    let current: String?
    let failed: Bool

    /* collapsed row text; state is read aloud with it */
    func accessibleLabel(open: Bool) -> String {
        let parts = [heading, current, failed ? "failed" : nil, open ? "expanded" : "collapsed"]

        return parts.compactMap { $0 }.joined(separator: ", ")
    }
}

enum ChatToolGroupRules {
    static func isOpen(_ key: String, in open: Set<String>) -> Bool {
        open.contains(key)
    }

    static func summary(heading: String, items: [ToolLine]) -> ChatToolGroupSummary {
        let running = items.last { $0.status == .running }
        let current = running.map { [$0.name, $0.summary].filter { !$0.isEmpty }.joined(separator: " ") }

        return ChatToolGroupSummary(heading: heading, current: current, failed: items.contains { $0.status == .failed })
    }
}
