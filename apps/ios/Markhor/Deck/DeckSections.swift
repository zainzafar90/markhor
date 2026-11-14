import Foundation

enum DeckItem: Hashable {
    case header(String)
    case card(String)
    case shelfToggle
    case away
    case devicesHeader
    case devices
}

struct DeckSection {
    let id: String
    let title: String
    let count: Int
    let items: [DeckItem]
}

enum DeckGroup: String {
    case needsYou = "Needs you"
    case failed = "Failed"
    case working = "Working"
    case done = "Done"
    case earlier = "Earlier"

    static func of(_ card: InboxCard) -> DeckGroup {
        switch card.status {
        case .needsYou: .needsYou
        case .failed: .failed
        case .working, .queued: .working
        case .done where card.unread: .done
        case .done, .stopped, .idle: .earlier
        }
    }
}

/* never re-sort core triage order */
enum DeckSections {
    static func build(cards: [InboxCard], shelf: [InboxCard], shelfOpen: Bool, away: Bool = false) -> [DeckSection] {
        var sections: [DeckSection] = away ? [DeckSection(id: "away", title: "Away", count: 1, items: [.away])] : []
        var current: (group: DeckGroup, items: [DeckItem])?

        func flush() {
            guard let run = current else {
                return
            }

            let id = "\(run.group.rawValue)-\(sections.count)"
            let items = [DeckItem.header(id)] + run.items

            sections.append(DeckSection(id: id, title: run.group.rawValue, count: run.items.count, items: items))
            current = nil
        }

        for card in cards {
            let group = DeckGroup.of(card)

            if current?.group != group {
                flush()
                current = (group, [])
            }

            current?.items.append(.card(card.key))
        }

        flush()

        if !shelf.isEmpty {
            let items: [DeckItem] = shelfOpen ? shelf.map { .card($0.key) } : []
            sections.append(DeckSection(id: "shelf", title: "Shelf", count: shelf.count, items: [.shelfToggle] + items))
        }

        return sections
    }
}
