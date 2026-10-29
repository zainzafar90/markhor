import Foundation

/* the only file that touches ChatHandle, so FFI changes stay local */
final class ChatCore: @unchecked Sendable {
    private let handle: ChatHandle
    private let events = ChatEvents()

    init(client: ZenroClient, conversationId: String) throws {
        handle = try client.openChat(conversationId: conversationId)
    }

    func listen(_ onChange: @escaping @Sendable (ChatPulls) -> Void) {
        events.onChange = onChange
        handle.subscribe(listener: events)
    }

    func close() {
        events.onChange = nil
    }

    func header() throws -> ChatHeader { try handle.header() }
    func status(of header: ChatHeader) -> CardStatus { cardStatus(header.status) }
    func settings() -> ChatSettingsView { handle.settings() }
    func hasOlder() -> Bool { handle.hasOlder() }
    func loadOlder() async throws { try await handle.loadOlder() }
    func toolDetail(key: String) async throws -> ToolDetail { try await handle.toolDetail(key: key) }
    func composerState(text: String, staged: Int) throws -> ComposerState {
        try handle.composerState(text: text, staged: UInt32(staged))
    }
    func draft() -> String { handle.draft() }
    func setDraft(_ text: String) throws { try handle.setDraft(text: text) }

    func rowsSince(_ revision: UInt64) -> RowDelta { handle.rowsSince(revision: revision) }
    func rows(_ keys: [String]) -> [ChatRow] { handle.rows(keys: keys) }
    func resetKeys(_ delta: RowDelta) -> [String] { handle.rowKeys() }

    func send(text: String, ids: [String], mode: SendMode, runId: String?) async throws -> SendReceipt {
        try await handle.send(text: text, attachmentIds: ids, mode: mode)
    }
    func retry(_ commandId: String) async throws { _ = try await handle.retrySend(commandId: commandId) }
    func removeQueued(_ commandId: String) throws { try handle.removeQueued(commandId: commandId) }
    func sendQueuedNow(_ commandId: String, runId: String?) async throws {
        try await handle.sendQueuedNow(commandId: commandId)
    }
    func stop(runId: String?) async throws { try await handle.stop() }

    func upload(bytes: Data, name: String, mime: String) async throws -> String {
        try await handle.uploadAttachmentBytes(bytes: bytes, name: name, mime: mime)
    }
    func upload(path: String, name: String, mime: String) async throws -> String {
        try await handle.uploadAttachmentFile(filePath: path, name: name, mime: mime)
    }
    func removeAttachment(_ id: String) async throws { try await handle.removeAttachment(attachmentId: id) }
    func models(_ agent: AgentKind) async throws -> ModelsView { try await handle.models(agent: agent) }
    func apply(_ change: SettingsChange) async throws -> ChatSettingsView {
        try await handle.applySettings(change: change)
    }

    private func cardStatus(_ status: ChatStatus) -> CardStatus {
        switch status {
        case .idle: .idle
        case .queued: .queued
        case .working: .working
        case .needsYou: .needsYou
        case .paused: .stopped
        }
    }
}

private final class ChatEvents: ChatListener, @unchecked Sendable {
    private let lock = NSLock()
    private var handler: (@Sendable (ChatPulls) -> Void)?

    var onChange: (@Sendable (ChatPulls) -> Void)? {
        get { lock.withLock { handler } }
        set { lock.withLock { handler = newValue } }
    }

    func onChatChange(change: ChatChange) {
        onChange?(Self.pulls(change))
    }

    private static func pulls(_ change: ChatChange) -> ChatPulls {
        switch change {
        case .rows: .rows
        case .header: .header
        case .composer: .composer
        case .settings: .settings
        }
    }
}
