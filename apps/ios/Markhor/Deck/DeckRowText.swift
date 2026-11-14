import Foundation

enum DeckRowTone: Equatable {
    case attention
    case failed
    case quiet
}

struct DeckRowLine: Equatable {
    let lead: String?
    let rest: String
    let tone: DeckRowTone
}

/* the muted second line of an inbox row */
enum DeckRowText {
    static func line(for card: InboxCard, shelved: Bool, nowMs: Int64) -> DeckRowLine {
        let since = card.waitingSinceMs ?? card.activeAtMs
        let rest = [card.projectName, ElapsedText.short(sinceMs: since, nowMs: nowMs)]
            .compactMap { $0 }
            .filter { !$0.isEmpty }
            .joined(separator: " \u{00B7} ")
        let (lead, tone) = leading(card, shelved: shelved)

        return DeckRowLine(lead: lead, rest: rest, tone: tone)
    }

    private static func leading(_ card: InboxCard, shelved: Bool) -> (String?, DeckRowTone) {
        if let ask = card.ask {
            return (ask.label, .attention)
        }

        if let note = card.unsentNote {
            return (note, .failed)
        }

        if card.status == .failed {
            return (card.failReason ?? "Failed", .failed)
        }

        if shelved && card.backgroundTasks == 0 {
            return ("Shelved", .quiet)
        }

        switch card.status {
        case .needsYou: return ("Needs you", .attention)
        case .working: return ("Working", .quiet)
        case .queued: return ("Queued", .quiet)
        default: return (nil, .quiet)
        }
    }
}

enum DeckFilter {
    /* machine and text; order of cards never changes */
    static func visible(_ cards: [InboxCard], serverId: String?, query: String) -> [InboxCard] {
        let needle = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()

        return cards.filter { card in
            if let serverId, card.serverId != serverId {
                return false
            }

            return needle.isEmpty || haystack(card).contains(needle)
        }
    }

    private static func haystack(_ card: InboxCard) -> String {
        [card.title, card.projectName, card.serverName].compactMap { $0 }.joined(separator: " ").lowercased()
    }
}
