import SwiftUI

/* the same chips as in a chat's composer */
struct NewChatStagedStrip: UIViewRepresentable {
    let staged: [StagedAttachment]
    let remove: (String) -> Void

    func makeUIView(context: Context) -> ComposerStagedStrip {
        ComposerStagedStrip()
    }

    func updateUIView(_ strip: ComposerStagedStrip, context: Context) {
        strip.remove = remove
        strip.show(staged)
    }
}
