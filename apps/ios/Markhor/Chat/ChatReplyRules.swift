import Foundation

enum ChatReplyRules {
    /* only the closing reply of a turn gets actions */
    static func showsActions(_ body: RowBody, later: some Sequence<RowBody>, running: Bool) -> Bool {
        guard case .assistant(let blocks, let streaming) = body, !streaming, !blocks.isEmpty else {
            return false
        }

        for next in later {
            switch next {
            case .assistant: return false
            case .user, .runEnd: return true
            default: continue
            }
        }

        return !running
    }
}
