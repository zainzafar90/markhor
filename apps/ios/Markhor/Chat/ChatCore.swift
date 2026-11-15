import Foundation

/* only file touching ChatHandle; FFI changes stay local */
final class ChatCore: @unchecked Sendable {
    private let handle: ChatHandle
    private let events = ChatEvents()
    private var subscription: ChatSubscription?

    init(client: MarkhorClient, conversationId: String, ticket: String?) throws {
        handle = try client.openChat(conversationId: conversationId, ticket: ticket)
    }

    func listen(_ onChange: @escaping @Sendable (ChatPulls) -> Void) throws {
        events.onChange = onChange
        subscription = try handle.subscribe(listener: events)
    }

    func close() {
        events.onChange = nil
        subscription?.cancel()
        subscription = nil
    }

    func header() throws -> ChatHeader { try handle.header() }
    func settings() -> ChatSettingsView { handle.settings() }
    func takeModelNote() -> String? { handle.takeModelNote() }
    func hasOlder() -> Bool { handle.hasOlder() }
    func loadOlder() async throws { try await handle.loadOlder() }
    func toolDetail(key: String) async throws -> ToolDetail { try await handle.toolDetail(key: key) }
    func composerState(text: String, staged: Int) throws -> ComposerState {
        try handle.composerState(text: text, staged: UInt32(staged))
    }
    func draft() -> String { handle.draft() }
    func skipIdleCompactionOnce() { handle.skipIdleCompactionOnce() }
    func draftProblem() -> String? { handle.draftProblem() }
    func setDraft(_ text: String) throws { try handle.setDraft(text: text) }
    func draftFiles() -> [AttachmentView] { handle.draftFiles() }
    func setAsideSavedMessages() throws -> Bool { try handle.setAsideSavedMessages() }

    func rowsSince(_ revision: UInt64) -> RowDelta { handle.rowsSince(revision: revision) }
    func rows(_ keys: [String]) -> [ChatRow] { handle.rows(keys: keys) }

    func send(text: String, ids: [String], mode: SendMode, runId: String?) async throws -> SendReceipt {
        try await handle.send(text: text, attachmentIds: ids, mode: mode, expectedRunId: runId)
    }
    func retry(_ commandId: String) async throws { _ = try await handle.retrySend(commandId: commandId) }
    func resolve(_ commandId: String, _ action: SendResolution) async throws {
        try await handle.resolveSend(commandId: commandId, action: action)
    }
    func sendQueuedNow(_ commandId: String, runId: String?) async throws {
        try await handle.sendQueuedNow(commandId: commandId, expectedRunId: runId)
    }
    func suggestions(_ found: ComposerTrigger) async throws -> Suggestions {
        try await handle.suggestions(found: found)
    }
    func editQueued(_ commandId: String, text: String) async throws {
        try await handle.editQueued(commandId: commandId, text: text)
    }
    func stop(runId: String?) async throws {
        guard let runId else {
            throw CoreError.Invalid(reason: "There is no run to stop.")
        }

        try await handle.stop(expectedRunId: runId)
    }

    func upload(bytes: Data, name: String, mime: String, thumbnail: Data?, id: String?) async throws -> String {
        try await handle.uploadAttachmentBytes(bytes: bytes, name: name, mime: mime, thumbnail: thumbnail, attachmentId: id)
    }
    func upload(path: String, name: String, mime: String, thumbnail: Data?, id: String?) async throws -> String {
        try await handle.uploadAttachmentFile(filePath: path, name: name, mime: mime, thumbnail: thumbnail, attachmentId: id)
    }
    func uploadPhase(_ id: String) -> UploadPhase { handle.uploadPhase(attachmentId: id) }
    func cancelWaiting(_ commandId: String) -> Bool { handle.cancelWaitingSend(commandId: commandId) }
    func thumbnail(_ id: String) async throws -> Data {
        try await handle.attachmentBytes(attachmentId: id, thumbnail: true)
    }
    func projectImage(_ path: String) async throws -> Data {
        try await handle.projectImageBytes(path: path)
    }
    func sendClosingReply(_ blockId: String, index: Int) async throws {
        _ = try await handle.sendClosingReply(blockId: blockId, index: UInt32(index))
    }
    func saveAttachment(_ id: String, to path: String) async throws {
        try await handle.attachmentToFile(attachmentId: id, destPath: path)
    }
    func heldFiles(_ commandId: String, text: String) throws -> [AttachmentView] {
        try handle.heldFiles(commandId: commandId, text: text)
    }
    func removeAttachment(_ id: String) async throws { try await handle.removeAttachment(attachmentId: id) }
    func models(_ agent: AgentKind) async throws -> ModelsView { try await handle.models(agent: agent) }
    func switchAgent(_ pick: AgentPick, model: String?) async throws -> SwitchedAgent {
        try await handle.switchAgent(agent: pick.agent, acpAgent: pick.acp, model: model)
    }
    func pendingSwitch() async throws -> PendingSwitchView? { try await handle.pendingSwitch() }
    func optionToggles(_ agent: AgentKind, _ model: String) -> [OptionToggle] { handle.optionToggles(agent: agent, model: model) }
    func applyOptions(_ change: OptionsChange) async throws -> ChatSettingsView {
        try await handle.applyAgentOptions(change: change)
    }
    func apply(_ change: SettingsChange) async throws -> ChatSettingsView {
        try await handle.applySettings(change: change)
    }
}

private final class ChatEvents: ChatListener, @unchecked Sendable {
    private let lock = NSLock()
    private var handler: (@Sendable (ChatPulls) -> Void)?

    var onChange: (@Sendable (ChatPulls) -> Void)? {
        get { lock.withLock { handler } }
        set { lock.withLock { handler = newValue } }
    }

    func onChatChange(changes: ChatChangeSet) {
        var pulls: ChatPulls = []

        if changes.rows { pulls.insert(.rows) }
        if changes.header { pulls.insert(.header) }
        if changes.composer { pulls.insert(.composer) }
        if changes.settings { pulls.insert(.settings) }

        onChange?(pulls)
    }
}
