import SafariServices
import SwiftUI
import UIKit

extension ChatViewController {
    func rowActions() -> ChatRowActions {
        ChatRowActions(
            link: { [weak self] in self?.open(link: $0) },
            tool: { [weak self] in self?.showTool($0) },
            ask: { [weak self] in self?.review($0) },
            resolve: { [weak self] in self?.viewModel.resolve($0, $1) },
            fork: { [weak self] in self?.openChat($0) },
            toggleReasoning: { [weak self] in self?.transcript.toggleReasoning($0) },
            toggleToolGroup: { [weak self] in self?.transcript.toggleToolGroup($0) },
            updating: { [weak self] in self?.viewModel.header.updating ?? false },
            thumbnail: { [weak self] in await self?.viewModel.thumbnail($0) },
            openImage: { [weak self] in self?.openImage($0) },
            cachedThumbnail: { [weak self] in self?.viewModel.thumbnails.image(galleryAttachmentKey(id: $0)) },
            retryUpload: { [weak self] in self?.viewModel.retryUpload($0) },
            cancelWaiting: { [weak self] in self?.viewModel.discardWaiting($0) },
            openTasks: { [weak self] in self?.showTasks() },
            projectThumbnail: { [weak self] in await self?.viewModel.projectThumbnail($0) },
            openProjectImage: { [weak self] in self?.openProjectImage($0, name: $1) },
            openProjectFile: { [weak self] in self?.showFiles(opening: $0) },
            openPage: { [weak self] in self?.playPage(path: $0) },
            pageKey: { [weak self] in PageCardMemory.key(chat: self?.viewModel.conversationId ?? "", path: $0) }
        )
    }

    func showTasks() {
        let current = viewModel.header
        let model = ChatBackgroundTasksModel(tasks: current.backgroundTasks, total: Int(current.backgroundTotal), wakeup: current.wakeupAt)
        let sheet = ChatBackgroundTasksSheet(model: model, close: { [weak self] in self?.dismissTop() })

        tasksModel = model
        SheetPresenter.present(sheet, from: self, detents: [.medium()])
    }

    func composerActions() -> ComposerActions {
        ComposerActions(
            edit: { [weak self] in self?.viewModel.edit($0) },
            send: { [weak self] in self?.viewModel.send(mode: $0) },
            stop: { [weak self] in self?.confirmStop() },
            attach: { [weak self] in self.map { $0.picker.present(from: $0) } },
            removeStaged: { [weak self] in self?.viewModel.unstage($0) },
            openStaged: { [weak self] in self?.openImage(id: $0.id, name: $0.name) },
            retryStaged: { [weak self] in self?.viewModel.retryUpload($0) },
            resolve: { [weak self] in self?.viewModel.resolve($0, $1) },
            resolveEdited: { [weak self] in self?.viewModel.resolveEdited($0) },
            sendNow: { [weak self] in self?.viewModel.sendQueuedNow($0) },
            openSettings: { [weak self] in self?.showSettings() },
            setAside: { [weak self] in self?.setAsideSaved() },
            suggest: { [weak self] in
                guard let core = self?.viewModel.core else { return Suggestions(items: [], note: nil) }
                return try await core.suggestions($0)
            },
            editQueued: { [weak self] in self?.editQueued($0) },
            reply: { [weak self] in self?.viewModel.sendClosingReply($0, index: $1) },
            compactFirst: { [weak self] in self?.viewModel.compactFirst() },
            sendWithoutCompacting: { [weak self] in self?.viewModel.sendWithoutCompacting() },
            dismissCacheNotice: { [weak self] in self?.viewModel.dismissCacheNotice() }
        )
    }

    func editQueued(_ message: QueuedMessage) {
        let shown = WeakSheet()
        let sheet = QueueEditSheet(
            text: message.text,
            save: { [weak self] in
                guard let self else { return nil }
                let problem = await viewModel.editQueued(message.commandId, text: $0)

                if problem == nil { dismiss(shown.controller) }

                return problem
            },
            close: { [weak self] in self?.dismiss(shown.controller) }
        )

        shown.controller = SheetPresenter.present(sheet, from: self, detents: [.medium(), .large()])
    }

    /* a late reply must not close another sheet */
    private func dismiss(_ sheet: UIViewController?) {
        guard let sheet, SheetPresenter.top(of: self) === sheet else {
            return
        }

        sheet.dismiss(animated: true)
    }

    func setAsideSaved() {
        do {
            _ = try viewModel.core.setAsideSavedMessages()
        } catch {
            toast("Saved messages could not be moved.")
        }
    }

    func confirmStop() {
        let alert = UIAlertController(title: "Stop this run?", message: viewModel.header.title, preferredStyle: .alert)

        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: "Stop", style: .destructive) { [weak self] _ in self?.viewModel.stop() })
        stopAlert = alert
        SheetPresenter.top(of: self).present(alert, animated: true)
    }

    func closeStopAlertIfRunEnded() {
        guard !viewModel.composer.running, let alert = stopAlert else {
            return
        }

        alert.dismiss(animated: true)
        stopAlert = nil
    }

    func openChat(_ id: String) {
        (splitViewController as? RootViewController)?.openChat(serverId: viewModel.serverId, id: id)
    }

    func dismissTop() {
        SheetPresenter.top(of: self).dismiss(animated: true)
    }

    func open(link: URL) {
        if let path = chatFileLink(target: link.relativeString) {
            showFiles(opening: path)
            return
        }

        guard ChatRichText.isSafe(link), let scheme = link.scheme?.lowercased() else {
            toast("That link type is not opened.")
            return
        }

        if AttentionNotice.isAppScheme(scheme) {
            routeMarkhor(link)
            return
        }

        SheetPresenter.top(of: self).present(SFSafariViewController(url: link), animated: true)
    }

    private func routeMarkhor(_ link: URL) {
        guard link.host == "chat", let id = link.pathComponents.dropFirst().first else {
            toast("That link is not for this app.")
            return
        }

        openChat(id)
    }

    private func showTool(_ tool: ToolLine) {
        Task { @MainActor in
            do {
                let detail = try await viewModel.core.toolDetail(key: tool.key)

                SheetPresenter.present(
                    ChatToolDetailSheet(detail: detail, close: { [weak self] in self?.dismissTop() }),
                    from: self, detents: [.medium(), .large()]
                )
            } catch {
                CoreLog.failed("tool-detail", error)
                toast(userMessage(for: error))
            }
        }
    }

    private func review(_ row: ChatRow) {
        guard !viewModel.header.updating else {
            toast("Updating\u{2026} try again in a moment.")
            return
        }

        let close: () -> Void = { [weak self] in self?.dismissTop() }

        switch row.body {
        case .approval(let chat, let id, _, _, .pending, _):
            SheetPresenter.present(
                ApprovalSheet(viewModel: ApprovalViewModel(model: self.model, serverId: self.viewModel.serverId, conversationId: chat, approvalId: id), model: self.model, close: close),
                from: self, detents: [.medium(), .large()]
            )
        case .question(let chat, let id, _, _, .pending):
            SheetPresenter.present(
                QuestionSheet(viewModel: QuestionViewModel(model: self.model, serverId: self.viewModel.serverId, conversationId: chat, questionId: id), close: close),
                from: self, detents: [.medium(), .large()]
            )
        default:
            break
        }
    }
}

final class WeakSheet {
    weak var controller: UIViewController?
}
