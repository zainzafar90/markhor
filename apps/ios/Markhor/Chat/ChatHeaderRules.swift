import Foundation

enum ChatHeaderMenuItem: Equatable {
    case files
    case changes
    case context(percent: Int)
}

enum ChatHeaderRules {
    /* percent shows only once the core reports it */
    static func menuItems(contextPercent: UInt8?) -> [ChatHeaderMenuItem] {
        let actions: [ChatHeaderMenuItem] = [.files, .changes]

        return contextPercent.map { actions + [.context(percent: Int(min($0, 100)))] } ?? actions
    }

    /* a blank line keeps the pill height */
    static func subtitle(project: String?, agent: String) -> String {
        let line = [project, agent].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: " \u{00B7} ")

        return line.isEmpty ? " " : line
    }

    static func contextTitle(percent: Int) -> String {
        "Context \(percent)% used"
    }
}
