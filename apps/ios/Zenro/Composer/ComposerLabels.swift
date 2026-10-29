import Foundation

/* never shows the raw id "default"; resolves it to a label */
enum ComposerLabels {
    static func model(_ settings: ChatSettingsView, _ models: ModelsView?) -> String {
        let list = models?.models ?? []

        if let match = list.first(where: { $0.id == settings.model }), !isPlaceholder(match.label) {
            return match.label
        }

        if isPlaceholder(settings.model) {
            return list.first(where: \.isDefault).map { isPlaceholder($0.label) ? "Default model" : $0.label } ?? "Default model"
        }

        return settings.model
    }

    static func effort(_ settings: ChatSettingsView) -> String {
        isPlaceholder(settings.effort) ? "Default effort" : settings.effort.capitalized
    }

    private static func isPlaceholder(_ value: String) -> Bool {
        let text = value.trimmingCharacters(in: .whitespaces).lowercased()

        return text.isEmpty || text == "default"
    }
}
