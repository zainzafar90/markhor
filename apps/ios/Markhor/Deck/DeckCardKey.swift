/* the same chat id can exist on two servers */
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
