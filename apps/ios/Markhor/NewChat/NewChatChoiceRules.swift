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

    /* one model is no choice */
    static func offersModels(_ models: [ModelOption]) -> Bool {
        models.count > 1
    }

    /* detached: even one branch is a choice */
    static func offersBranches(_ list: BranchList?) -> Bool {
        guard let list else {
            return false
        }

        return list.branches.count > (list.current == nil ? 0 : 1)
    }
}
