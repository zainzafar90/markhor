/* chat ids repeat across servers */
enum DeckCardKey {
    static func make(serverId: String, id: String) -> String {
        "\(serverId)/\(id)"
    }
}

extension InboxCard {
    var key: String {
        DeckCardKey.make(serverId: serverId, id: id)
    }
}
