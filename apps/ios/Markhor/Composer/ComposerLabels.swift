import Foundation

enum ComposerLabels {
    static func isPlaceholder(_ value: String) -> Bool {
        let text = value.trimmingCharacters(in: .whitespaces).lowercased()

        return text.isEmpty || text == "default"
    }

    static func modelTitle(model: String, effort: String) -> String {
        isPlaceholder(effort) ? model : "\(model) \(effort.trimmingCharacters(in: .whitespaces).capitalized)"
    }
}
