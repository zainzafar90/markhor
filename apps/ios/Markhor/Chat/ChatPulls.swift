import Foundation

/* which snapshots the core says changed */
struct ChatPulls: OptionSet {
    let rawValue: Int

    static let rows = ChatPulls(rawValue: 1)
    static let header = ChatPulls(rawValue: 2)
    static let composer = ChatPulls(rawValue: 4)
    static let settings = ChatPulls(rawValue: 8)
    static let all: ChatPulls = [.rows, .header, .composer, .settings]
}
