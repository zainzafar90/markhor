import Foundation

/* the composer a layout switch hands to the rebuilt chat */
struct ComposerCarry {
    let from: ChatViewModel
    let text: String
    let staged: [StagedAttachment]
}

extension ChatViewModel {
    func carried() -> ComposerCarry {
        flushDraft()

        return ComposerCarry(from: self, text: text, staged: staged)
    }

    func resume(_ carry: ComposerCarry) {
        text = carry.text
        staged = carry.staged
        carry.from.successor = self
        refreshComposer()
    }
}

extension ChatViewModel {
    /* an upload that outlives a layout switch lands in the rebuilt composer */
    var current: ChatViewModel {
        successor?.current ?? self
    }
}
