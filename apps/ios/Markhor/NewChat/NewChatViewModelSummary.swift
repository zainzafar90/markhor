import Foundation

extension NewChatViewModel {
    var several: Bool {
        groups.count > 1
    }

    var project: ProjectOption? {
        group?.projects.first { $0.id == projectId }
    }

    private var group: ServerProjects? {
        groups.first { $0.serverId == serverId }
    }

    var chipTitle: String {
        let name = project?.name ?? "No project"

        return several ? "\(name) · \(group?.name ?? "")" : name
    }

    var ready: Bool {
        if case .ready = load { true } else { false }
    }

    var canStart: Bool {
        guard ready else {
            return false
        }

        return !starting && agent != nil && !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }
}
