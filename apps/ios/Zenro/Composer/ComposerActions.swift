import Foundation

enum ComposerSetting {
    case model
    case effort
    case permission
    case plan
}

struct ComposerActions {
    var edit: (String) -> Void
    var send: (SendMode) -> Void
    var stop: () -> Void
    var attach: () -> Void
    var removeStaged: (String) -> Void
    var removeQueued: (String) -> Void
    var sendNow: (String) -> Void
    var setting: (ComposerSetting) -> Void
}
