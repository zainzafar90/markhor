import UIKit

@MainActor
final class ChatViewModel {
    let core: ChatCore
    let model: AppModel
    let serverId: String
    let conversationId: String

    static let detailsDidChange = Notification.Name("markhor.chatDetails.didChange")

    var key: String {
        DeckCardKey.make(serverId: serverId, id: conversationId)
    }
    private(set) var store = ChatRowStore()
    private(set) var header: ChatHeader
    private(set) var status: CardStatus
    private(set) var composer: ComposerState
    private(set) var settings: ChatSettingsView
    private(set) var models: ModelsView?
    var text = ""
    var staged: [StagedAttachment] = []
    let thumbnails = ChatThumbnailCache()
    let locals = ChatLocalUploads()
    var waitClock = ChatWaitClock()
    var successor: ChatViewModel?
    var onRows: (ChatRowChange) -> Void = { _ in }
    var onHeader: () -> Void = {}
    var onComposer: () -> Void = {}
    var onSettings: () -> Void = {}
    var onProblem: (String) -> Void = { _ in }
    var draftTask: Task<Void, Never>?
    var loadingOlder = false
    var cacheDismissedFor: String?
    /* an Edit is still discarding its held send */
    var recovering = false
    private var relay: ChatFrameRelay?
    private var closed = false

    init(model: AppModel, serverId: String, conversationId: String) throws {
        let core = try ChatCore(client: try model.client(for: serverId), conversationId: conversationId, ticket: model.ticket(for: serverId))
        let header = try core.header()
        let draft = core.draft()

        self.core = core
        self.model = model
        self.serverId = serverId
        self.conversationId = conversationId
        self.header = header
        status = header.status
        settings = core.settings()
        text = draft
        staged = stagedAgain(core.draftFiles())
        composer = try core.composerState(text: draft, staged: staged.count)
    }

    func start() {
        relay = ChatFrameRelay { [weak self] pulls in self?.deliver(pulls) }
        pullRows()
        loadModels()
        loadIdleMode()
        loadStagedThumbnails()
        do {
            try core.listen { [weak self] pulls in
                DispatchQueue.main.async { MainActor.assumeIsolated { self?.relay?.request(pulls) } }
            }
        } catch {
            CoreLog.failed("chat-subscribe", error)
            onProblem(userMessage(for: error))
        }
    }

    func stopListening() {
        guard !closed else {
            return
        }

        closed = true
        relay?.stop()
        relay = nil
        core.close()
        flushDraft()
    }

    private func loadModels() {
        Task { @MainActor in
            let agent = settings.agent

            do {
                let found = try await core.models(agent)

                /* a late reply belongs to the old agent */
                guard agent == settings.agent else {
                    return
                }

                models = found
                onSettings()
            } catch {
                CoreLog.failed("chat-models", error)
            }
        }
    }

    private func deliver(_ pulls: ChatPulls) {
        if pulls.contains(.header) {
            pullHeader()
        }

        if pulls.contains(.settings) {
            let agent = settings.agent

            settings = core.settings()
            onSettings()
            NotificationCenter.default.post(name: Self.detailsDidChange, object: self)

            if let note = core.takeModelNote() {
                onProblem(note)
            }

            if settings.agent != agent {
                models = nil
                loadModels()
            }
        }

        if pulls.contains(.composer) {
            refreshComposer()
        }

        if pulls.contains(.rows) {
            pullRows()
        }
    }

    private func pullHeader() {
        do {
            header = try core.header()
            status = header.status
            onHeader()
            NotificationCenter.default.post(name: Self.detailsDidChange, object: self)
        } catch {
            CoreLog.failed("chat-header", error)
        }
    }

    func refreshComposer() {
        staged = staged.map { item in
            var next = item

            next.phase = core.uploadPhase(item.id)

            return next
        }

        do {
            composer = try core.composerState(text: text, staged: staged.count)
            composer.canSend = composer.canSend && !recovering
            onComposer()
        } catch {
            CoreLog.failed("chat-composer", error)
        }
    }

    private func pullRows() {
        let delta = core.rowsSince(store.revision)
        let change = store.apply(delta) { [core] in core.rows($0) }

        if change == .reset {
            store.rebuild(keys: delta.keys, rows: core.rows(delta.keys), revision: delta.revision)
            onRows(.reset)
            return
        }

        if case .delta(_, let updated) = change, updated.isEmpty, delta.inserted.isEmpty, delta.removed.isEmpty {
            return
        }

        onRows(change)
    }
}

struct StagedAttachment: Equatable {
    let id: String
    let name: String
    let isImage: Bool
    var thumbnail: UIImage?
    var phase: UploadPhase = .ready
}
