import Foundation

/* composer a layout switch carries over */
struct ComposerCarry {
    let from: ChatViewModel
    let text: String
    let staged: [StagedAttachment]
    let recovering: Bool
}

extension ChatViewModel {
    func carried() -> ComposerCarry {
        flushDraft()

        return ComposerCarry(from: self, text: text, staged: staged, recovering: recovering)
    }

    func resume(_ carry: ComposerCarry) {
        text = carry.text
        staged = carry.staged
        carry.from.locals.ids.forEach { id in
            carry.from.locals.item(id).map { locals.keep($0, for: id) }
        }
        carry.from.staged = []
        recovering = carry.recovering
        carry.from.successor = self
        refreshComposer()
    }
}

extension ChatViewModel {
    /* uploads finishing mid-switch land in rebuilt composer */
    var current: ChatViewModel {
        successor?.current ?? self
    }
}
