import Foundation

enum ComposerLabels {
    static func isPlaceholder(_ value: String) -> Bool {
        let text = value.trimmingCharacters(in: .whitespaces).lowercased()

        return text.isEmpty || text == "default"
    }

    static func pill(model: String, effort: String) -> ComposerPillParts {
        ComposerPillParts(name: model, effort: isPlaceholder(effort) ? nil : effortWord(effort))
    }

    /* web effortName: xhigh reads Extra High */
    static func effortWord(_ effort: String) -> String {
        let text = effort.trimmingCharacters(in: .whitespaces)

        return text.lowercased() == "xhigh" ? "Extra High" : text.capitalized
    }

    static func modelTitle(model: String, effort: String) -> String {
        pill(model: model, effort: effort).title
    }

    static let typePrompt = "Type what the agent should change."
    static let steerPlaceholder = "Steer the agent"

    /* long prompt cannot fit beside controls */
    static func placeholder(reason: String) -> String {
        reason == typePrompt ? steerPlaceholder : reason
    }
}

struct ComposerPillParts: Equatable {
    let name: String
    let effort: String?

    var title: String {
        effort.map { "\(name) \($0)" } ?? name
    }
}
