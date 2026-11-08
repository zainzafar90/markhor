import Foundation

enum NewChatChoiceRules {
    static func isPicked(_ option: ModelOption, picked: String?) -> Bool {
        guard let picked else {
            return option.isDefault
        }

        return option.id == picked
    }

    static func modelTitle(_ models: [ModelOption], picked: String?) -> String {
        models.first { isPicked($0, picked: picked) }?.label ?? "Default"
    }

    /* a lone non-default still differs from Default */
    static func offersModels(_ models: [ModelOption]) -> Bool {
        models.count > 1 || models.first?.isDefault == false
    }

    static func offersBranches(_ list: BranchList?) -> Bool {
        list?.branches.contains { $0.name != list?.startsFrom } == true
    }

    /* a local `origin/x` hides the remote one; git resolves it too */
    static func menuBranches(_ branches: [BranchOption]) -> [BranchOption] {
        branches.filter { option in
            option.isRemote == false || !branches.contains { $0.name == option.name && !$0.isRemote }
        }
    }
}

extension ServerProjects {
    func adding(_ project: ProjectOption) -> ServerProjects {
        var next = self

        next.projects.removeAll { $0.id == project.id }
        next.projects.insert(project, at: 0)

        return next
    }
}
