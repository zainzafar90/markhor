import Foundation

/* the composer a layout switch hands to the rebuilt chat */
struct ComposerCarry {
    let text: String
    let staged: [StagedAttachment]
}

extension ChatViewModel {
    func carried() -> ComposerCarry {
        flushDraft()

        return ComposerCarry(text: text, staged: staged)
    }

    func resume(_ carry: ComposerCarry) {
        text = carry.text
        staged = carry.staged
        refreshComposer()
    }
}
