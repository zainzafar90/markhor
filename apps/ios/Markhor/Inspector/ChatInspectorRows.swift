import Foundation

struct InspectorRow: Equatable {
    let label: String
    let value: String
}

enum ChatInspectorRows {
    static func make(header: ChatHeader?, settings: ChatSettingsView) -> [InspectorRow] {
        let permission = settings.permissionOptions.first { $0.kind == settings.permission }?.label

        return [
            header?.projectName.map { InspectorRow(label: "Project", value: $0) },
            InspectorRow(label: "Agent", value: settings.agent.displayName),
            InspectorRow(label: "Model", value: settings.modelLabel),
            InspectorRow(label: "Effort", value: settings.effort.prefix(1).uppercased() + settings.effort.dropFirst()),
            permission.map { InspectorRow(label: "Permission", value: $0) },
            InspectorRow(label: "Plan mode", value: settings.plan ? "On" : "Off"),
            header?.contextPercent.map { InspectorRow(label: "Context used", value: "\($0)%") },
        ].compactMap { $0 }
    }
}
