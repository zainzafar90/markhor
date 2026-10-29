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

    func flushDraft() {
        draftTask?.cancel()

        do {
            try core.setDraft(text)
        } catch {
            CoreLog.failed("set-draft", error)
        }
    }

    func send(mode: SendMode) {
        guard composer.canSend else {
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
            self?.text = body
            self?.staged = attachments
            self?.refreshComposer()
        }
    }

    func stop() {
        Haptics.stop()

        let runId = composer.stopRunId

        run("stop") { [core] in try await core.stop(runId: runId) }
    }

    func retry(_ commandId: String) {
        run("retry") { [core] in try await core.retry(commandId) }
    }

    func removeQueued(_ commandId: String) {
        do {
            try core.removeQueued(commandId)
        } catch {
            CoreLog.failed("remove-queued", error)
            onProblem(userMessage(for: error))
        }
    }

    func sendQueuedNow(_ commandId: String) {
        let runId = steerRunId

        run("send-now") { [core] in try await core.sendQueuedNow(commandId, runId: runId) }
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
