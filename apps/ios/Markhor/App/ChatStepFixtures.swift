import UIKit

/* "-screen chat-steps:5", "chat-thinking-open:5" */
@MainActor
enum ChatStepFixtures {
    static func focus(_ chat: ChatViewController, key: String, open: Bool) {
        let transcript = chat.transcript!

        guard let path = transcript.dataSource.indexPath(for: key) else {
            return
        }

        transcript.following = false

        if open {
            transcript.toggleToolGroup(key)
        }

        transcript.collectionView.scrollToItem(at: path, at: .centeredVertically, animated: false)
    }
}
