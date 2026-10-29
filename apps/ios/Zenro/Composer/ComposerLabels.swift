import Foundation

/* never shows the raw id "default"; resolves it to a label */
enum ComposerLabels {
    static func model(_ settings: ChatSettingsView, _ models: ModelsView?) -> String {
        let list = models?.models ?? []

        guard models != nil else {
            return isPlaceholder(settings.model) ? settings.agent.displayName : settings.model
        }

        if let match = list.first(where: { $0.id == settings.model }), !isPlaceholder(match.label) {
            return match.label
        }

        if isPlaceholder(settings.model) {
            return list.first(where: \.isDefault).map { isPlaceholder($0.label) ? settings.agent.displayName : $0.label } ?? settings.agent.displayName
        }

        return settings.model
    }

    static func effort(_ settings: ChatSettingsView) -> String {
        isPlaceholder(settings.effort) ? "Default" : settings.effort.capitalized
    }

    static func isPlaceholder(_ value: String) -> Bool {
        let text = value.trimmingCharacters(in: .whitespaces).lowercased()

        return text.isEmpty || text == "default"
    }
}
