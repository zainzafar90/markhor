import Foundation

enum NewChatChoiceRules {
    /* a menu longer than this is not a menu */
    static let branchLimit = 40

    static func isPicked(_ option: ModelOption, picked: String?) -> Bool {
        guard let picked else {
            return option.isDefault
        }

        return option.id == picked
    }

    static func modelTitle(_ models: [ModelOption], picked: String?) -> String {
        models.first { isPicked($0, picked: picked) }?.label ?? "Model"
    }

    /* one model is no choice */
    static func offersModels(_ models: [ModelOption]) -> Bool {
        models.count > 1
    }

    static func shown(_ list: BranchList?) -> [BranchOption] {
        Array((list?.branches ?? []).prefix(branchLimit))
    }

    static func offersBranches(_ list: BranchList?) -> Bool {
        (list?.branches.count ?? 0) > 1
    }
}
