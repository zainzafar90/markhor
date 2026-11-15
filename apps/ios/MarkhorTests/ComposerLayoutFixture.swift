import UIKit
@testable import Markhor

enum ComposerLayoutFixture {
    static let settings = ChatSettingsView(
        agent: .claude, acpAgent: nil, model: "default", modelLabel: "Opus", effort: "default", permission: .ask,
        permissionOptions: [], plan: false, fastMode: nil, thinking: nil, revision: 1, canChange: true
    )

    @MainActor
    static var actions: ComposerActions {
        ComposerActions(
            edit: { _ in }, send: { _ in }, stop: {}, attach: {}, removeStaged: { _ in }, openStaged: { _ in }, retryStaged: { _ in },
            resolve: { _, _ in }, resolveEdited: { _ in }, sendNow: { _ in }, openSettings: {}, setAside: {},
            suggest: { _ in Suggestions(items: [], note: nil) }, editQueued: { _ in }, reply: { _, _ in }, compactFirst: {}, sendWithoutCompacting: {}, dismissCacheNotice: {}
        )
    }

    static func state(running: Bool = false, steer: SteerAvailability = .hidden(reason: nil), closing: ClosingBox? = nil) -> ComposerState {
        ComposerState(
            canSend: false, blockedReason: nil, savedUnreadable: false, running: running, offline: false,
            defaultMode: .queue, steer: steer, stopRunId: running ? "run" : nil, stopping: false, queued: [],
            closing: closing, wait: .none
        )
    }
}
