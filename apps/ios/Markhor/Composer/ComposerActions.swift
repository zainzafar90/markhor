import Foundation

struct ComposerActions {
    var edit: (String) -> Void
    var send: (SendMode) -> Void
    var stop: () -> Void
    var attach: () -> Void
    var removeStaged: (String) -> Void
    var openStaged: (StagedAttachment) -> Void
    var retryStaged: (String) -> Void
    var resolve: (String, SendResolution) -> Void
    var resolveEdited: (String) -> Void
    var sendNow: (String) -> Void
    var openSettings: () -> Void
    var setAside: () -> Void
    var suggest: (ComposerTrigger) async throws -> Suggestions
    var editQueued: (QueuedMessage) -> Void
    var reply: (String, Int) -> Void
    var compactFirst: () -> Void
    var sendWithoutCompacting: () -> Void
    var dismissCacheNotice: () -> Void
}
