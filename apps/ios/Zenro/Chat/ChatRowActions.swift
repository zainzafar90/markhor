import Foundation

struct ChatRowActions {
    var link: (URL) -> Void
    var tool: (ToolLine) -> Void
    var ask: (ChatRow) -> Void
    var retry: (String) -> Void
    var fork: (String) -> Void
    var toggleReasoning: (String) -> Void
}
