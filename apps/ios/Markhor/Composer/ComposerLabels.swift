import Foundation

enum ComposerLabels {
    static func isPlaceholder(_ value: String) -> Bool {
        let text = value.trimmingCharacters(in: .whitespaces).lowercased()

        return text.isEmpty || text == "default"
    }

    static func modelTitle(model: String, effort: String) -> String {
        isPlaceholder(effort) ? model : "\(model) \(effort.trimmingCharacters(in: .whitespaces).capitalized)"
    }

    static let typePrompt = "Type what the agent should change."
    static let steerPlaceholder = "Steer the agent"

    /* the long prompt cannot fit beside mic and stop */
    static func placeholder(reason: String) -> String {
        reason == typePrompt ? steerPlaceholder : reason
    }
}
