import Foundation

struct ChatToolGroupSummary: Equatable {
    let heading: String
    let current: String?
    let failed: Bool
    let working: Bool
    let icon: ChatStepIcon

    /* collapsed row text; state is read aloud with it */
    func accessibleLabel(open: Bool) -> String {
        let failure = failed && !heading.contains("failed") ? "failed" : nil
        let parts = [heading, current, failure, open ? "expanded" : "collapsed"]

        return parts.compactMap { $0 }.joined(separator: ", ")
    }
}

enum ChatToolGroupRules {
    static func isOpen(_ key: String, in open: Set<String>) -> Bool {
        open.contains(key)
    }

    /* one step reads as its own words; a run keeps the count */
    static func summary(heading: String, items: [ToolLine]) -> ChatToolGroupSummary {
        let running = items.last { $0.status == .running }
        let single = items.count == 1 ? items.first : nil

        return ChatToolGroupSummary(
            heading: single.map(ChatStepWords.words) ?? heading,
            current: single == nil ? running.map(ChatStepWords.words) : nil,
            failed: items.contains { $0.status == .failed },
            working: running != nil,
            icon: ChatStepIcon.of(items)
        )
    }
}
