import UIKit

extension ChatViewModel {
    func edit(_ value: String) {
        text = value
        refreshComposer()
        draftTask?.cancel()
        draftTask = Task { [weak self] in
            try? await Task.sleep(nanoseconds: 400_000_000)

            guard !Task.isCancelled else {
                return
            }

            self?.flushDraft()
        }
    }

    @discardableResult
    func flushDraft() -> Bool {
        draftTask?.cancel()

        do {
            try core.setDraft(text)

            return true
        } catch {
            CoreLog.failed("set-draft", error)

            return false
        }
    }

    /* the held send goes only once text and files are on disk */
    func resolveEdited(_ commandId: String) {
        draftTask?.cancel()

        let files: [AttachmentView]

        do {
            files = try core.heldFiles(commandId, text: text)
        } catch {
            CoreLog.failed("held-files", error)
            onProblem("Your message could not be saved to edit.")

            return
        }

        recovering = true
        refreshComposer()

        Task { @MainActor in
            let problem = await model.perform("resolve-send") { [core] in try await core.resolve(commandId, .discard) }
            let target = current

            recovering = false
            target.recovering = false

            if let problem {
                target.refreshComposer()
                onProblem(problem)

                return
            }

            target.staged += stagedAgain(files)
            target.refreshComposer()
            target.loadStagedThumbnails()
        }
    }

    func send(mode: SendMode) {
        guard composer.canSend, !recovering else {
            return
        }

        let body = text
        let attachments = staged
        let runId = steerRunId

        Haptics.send()
        text = ""
        staged = []
        refreshComposer()
        flushDraft()
        run("send") { [core] in
            _ = try await core.send(text: body, ids: attachments.map(\.id), mode: mode, runId: runId)
        } restore: { [weak self] in
            self?.restoreRejected(text: body, staged: attachments)
        }
    }

    /* the rebuilt chat owns the composer; the draft survives a kill */
    func restoreRejected(text sent: String, staged files: [StagedAttachment]) {
        let target = current

        target.text = restoredText(current: target.text, sent: sent)
        target.staged = files + target.staged
        target.refreshComposer()
        target.flushDraft()
    }

    func stop() {
        Haptics.stop()

        let runId = composer.stopRunId

        run("stop") { [core] in try await core.stop(runId: runId) }
    }

    func resolve(_ commandId: String, _ action: SendResolution) {
        run("resolve-send") { [core] in
            if action == .retry {
                try await core.retry(commandId)
            } else {
                try await core.resolve(commandId, action)
            }
        }
    }

    func sendQueuedNow(_ commandId: String) {
        let runId = steerRunId

        run("send-now") { [core] in try await core.sendQueuedNow(commandId, runId: runId) }
    }

    /* nil on success, else the message to show */
    func editQueued(_ commandId: String, text: String) async -> String? {
        await model.perform("edit-queued") { [core] in try await core.editQueued(commandId, text: text) }
    }

    func loadOlder() {
        guard !loadingOlder, core.hasOlder() else {
            return
        }

        loadingOlder = true
        Task { @MainActor in
            let problem = await model.perform("load-older") { [core] in try await core.loadOlder() }

            loadingOlder = false

            if let problem {
                onProblem(problem)
            }
        }
    }

    var steerRunId: String? {
        if case .ready(let runId) = composer.steer {
            return runId
        }

        return nil
    }

    func run(_ name: String, _ work: @escaping () async throws -> Void, restore: @escaping () -> Void = {}) {
        Task { @MainActor in
            if let problem = await model.perform(name, work) {
                restore()
                onProblem(problem)
            }
        }
    }
}

/* a failed send returns ahead of newer typing */
func restoredText(current: String, sent: String) -> String {
    current.isEmpty ? sent : sent + "\n" + current
}

/* files of a refused send return to the composer */
func stagedAgain(_ files: [AttachmentView]) -> [StagedAttachment] {
    files.map { StagedAttachment(id: $0.attachmentId, name: $0.name, isImage: $0.isImage, thumbnail: nil) }
}
