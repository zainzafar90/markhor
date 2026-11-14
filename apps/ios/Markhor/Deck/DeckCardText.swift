import UIKit

struct DeckCardDetail {
    let text: NSAttributedString
    let showsReview: Bool

    static func make(for card: InboxCard) -> DeckCardDetail? {
        guard let detail = body(for: card) else {
            return nil
        }

        let dot = NSMutableAttributedString(string: "\u{00B7}  ", attributes: [
            .font: R4Font.ui(13, .regular, style: .footnote),
            .foregroundColor: UIColor.r4(\.faint),
        ])

        dot.append(detail.text)
        return DeckCardDetail(text: dot, showsReview: detail.showsReview)
    }

    static func body(for card: InboxCard) -> DeckCardDetail? {
        if let ask = card.ask {
            return DeckCardDetail(text: plain(ask.label, .r4(\.muted)), showsReview: true)
        }

        if let note = card.unsentNote {
            return DeckCardDetail(text: plain(note, .r4(\.failed)), showsReview: false)
        }

        if card.status == .failed, let reason = card.failReason {
            return DeckCardDetail(text: plain(reason, .r4(\.failed)), showsReview: false)
        }

        if card.status == .done, let changes = card.changes {
            return DeckCardDetail(text: counts(changes), showsReview: false)
        }

        return nil
    }

    private static func plain(_ text: String, _ color: UIColor) -> NSAttributedString {
        NSAttributedString(string: text, attributes: [
            .font: R4Font.ui(13, .regular, style: .footnote),
            .foregroundColor: color,
        ])
    }

    private static func counts(_ changes: CardChanges) -> NSAttributedString {
        let font = R4Font.mono(12, .regular, style: .footnote)
        let text = NSMutableAttributedString(
            string: "+\(changes.added)", attributes: [.font: font, .foregroundColor: UIColor.r4(\.done)]
        )

        text.append(NSAttributedString(
            string: "  \u{2212}\(changes.removed)", attributes: [.font: font, .foregroundColor: UIColor.r4(\.failed)]
        ))

        return text
    }
}

enum DeckCardSpeech {
    static func label(for card: InboxCard) -> String {
        [card.title, card.projectName, card.serverName.map { "Runs on \($0)" }, card.status.word, card.ask?.label, card.failReason]
            .compactMap { $0 }
            .joined(separator: ", ")
    }
}
