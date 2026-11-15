import UIKit

/* "-screen chat-queue:4", "chat-wait:show-demo", "chat-gallery:gallery-demo" */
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
        case "chat-wait": await wait(chat)
        case "chat-uploading": await ChatUploadFixtures.send(chat, failing: false)
        case "chat-upload-failed": await ChatUploadFixtures.send(chat, failing: true)
        case "chat-gallery": await gallery(chat, id: "demo-gallery-sent-0", name: "broken-layout.png")
        case "chat-gallery-tall": await gallery(chat, path: "shots/long-tall.png", name: "long-tall.png")
        case "chat-gallery-one": await gallery(chat, path: "shots/settings.png", name: "settings.png")
        case "chat-artifacts": await artifacts(chat, large: false)
        case "chat-artifacts-large": await artifacts(chat, large: true)
        case "chat-page-play": chat.playPage(path: "pages/pulse.html")
        case "chat-focus": chat.composer.field.becomeFirstResponder()
        case "chat-menu": openMenu(chat)
        case "chat-text": chat.viewModel.edit("Please also check the Android side and make sure the queue survives a restart.")
        case "chat-staged": staged(chat)
        case "chat-quick": await quick(chat)
        case "chat-settings": chat.showSettings()
        case "chat-longtitle": longTitle(chat)
        case "chat-steps": ChatStepFixtures.focus(chat, key: "t1", open: false)
        case "chat-looked": ChatStepFixtures.focus(chat, key: "t-looked1", open: false)
        case "chat-thinking": ChatStepFixtures.focus(chat, key: "t-think1", open: false)
        case "chat-thinking-open": ChatStepFixtures.focus(chat, key: "t-think1", open: true)
        default: await grid(chat, name: parts[0])
        }
    }

    private static func openMenu(_ chat: ChatViewController) {
        if #available(iOS 17.4, *) {
            chat.header.more.performPrimaryAction()
        }
    }

    private static func grid(_ chat: ChatViewController, name: String) async {
        guard name.hasPrefix("chat-grid-") else {
            return
        }

        await ChatUploadFixtures.grid(chat, spec: String(name.dropFirst("chat-grid-".count)))
    }

    private static func queue(_ chat: ChatViewController) async {
        for text in ["Also update the README", "Then run the full suite"] {
            chat.viewModel.edit(text)
            chat.viewModel.send(mode: .queue)
            try? await Task.sleep(nanoseconds: 150_000_000)
        }
    }

    /* sends into the slow show chat */
    private static func wait(_ chat: ChatViewController) async {
        chat.viewModel.edit("Add the settings row")
        chat.viewModel.send(mode: .queue)
    }

    /* waits for the thumbnails the gallery lists */
    private static func gallery(_ chat: ChatViewController, id: String? = nil, path: String? = nil, name: String) async {
        try? await Task.sleep(nanoseconds: 1_500_000_000)

        if let id {
            chat.openImage(id: id, name: name)
        } else if let path {
            chat.openProjectImage(path, name: name)
        }
    }

    /* waits for the thumbnails the list shows */
    private static func artifacts(_ chat: ChatViewController, large: Bool) async {
        chat.showArtifacts()
        try? await Task.sleep(nanoseconds: 1_200_000_000)

        guard large, let sheet = SheetPresenter.top(of: chat).sheetPresentationController else {
            return
        }

        sheet.animateChanges { sheet.selectedDetentIdentifier = .large }
    }

    private static func staged(_ chat: ChatViewController) {
        chat.viewModel.staged = [StagedAttachment(id: "fixture", name: "screenshot-2026-10-29.png", isImage: true, thumbnail: nil)]
        chat.viewModel.refreshComposer()
        chat.composer.field.becomeFirstResponder()
    }

    private static func quick(_ chat: ChatViewController) async {
        try? await Task.sleep(nanoseconds: 2_500_000_000)
        chat.composer.field.becomeFirstResponder()
    }

    private static func longTitle(_ chat: ChatViewController) {
        var header = chat.viewModel.header

        header.title = "Investigate why the flaky sync test fails only on the second CI run of the day"
        chat.header.show(header, status: chat.viewModel.status)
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
