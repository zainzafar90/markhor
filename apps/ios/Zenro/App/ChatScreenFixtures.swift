import UIKit

/* "-screen chat-queue:4", "chat-steer:4", "chat-reasoning:1" */
@MainActor
enum ChatScreenFixtures {
    static func run(_ name: String, root: RootViewController) async {
        let parts = name.split(separator: ":", maxSplits: 1).map(String.init)

        guard parts.count == 2 else {
            return
        }

        ScreenFixtures.chat(parts[1], root)
        try? await Task.sleep(nanoseconds: 600_000_000)

        guard let chat = root.topViewController as? ChatViewController else {
            return
        }

        switch parts[0] {
        case "chat-queue": await queue(chat)
        case "chat-steer": steer(chat)
        case "chat-reasoning": reasoning(chat)
        default: break
        }
    }

    private static func queue(_ chat: ChatViewController) async {
        for text in ["Also update the README", "Then run the full suite"] {
            chat.viewModel.edit(text)
            chat.viewModel.send(mode: .queue)
            try? await Task.sleep(nanoseconds: 150_000_000)
        }
    }

    private static func steer(_ chat: ChatViewController) {
        chat.viewModel.edit("Use the pinned clock instead")
        chat.composer.useSteer()
    }

    private static func reasoning(_ chat: ChatViewController) {
        let transcript = chat.transcript!
        let key = transcript.viewModel.store.keys.first { key in
            if case .reasoning? = transcript.viewModel.store.row(key)?.body {
                return true
            }

            return false
        }

        guard let key, let path = transcript.dataSource.indexPath(for: key) else {
            return
        }

        transcript.following = false
        transcript.toggleReasoning(key)
        transcript.collectionView.scrollToItem(at: path, at: .centeredVertically, animated: false)
    }
}
