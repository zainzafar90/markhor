import Foundation

enum PullRequestWriteRules {
    /* the server's own cap, in characters */
    static let commentCap = 64 * 1024

    enum CommentCheck: Equatable {
        case ready(String)
        case empty
        case tooLong
    }

    static func checkComment(_ raw: String) -> CommentCheck {
        let text = raw.trimmingCharacters(in: .whitespacesAndNewlines)

        if text.isEmpty {
            return .empty
        }

        return text.unicodeScalars.count > commentCap ? .tooLong : .ready(text)
    }

    static func problem(_ check: CommentCheck) -> String? {
        switch check {
        case .empty: "Write a comment first."
        case .tooLong: "That comment is too long."
        case .ready: nil
        }
    }

    /* closed and merged pull requests take no review */
    static func canWrite(_ state: PullRequestState) -> Bool {
        state == .open || state == .draft
    }
}
