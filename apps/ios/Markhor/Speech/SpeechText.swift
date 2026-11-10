import Foundation

/* spoken text: no code, marks or link addresses */
enum SpeechText {
    static func of(_ body: RowBody) -> String? {
        guard case .assistant(let blocks, _) = body else {
            return nil
        }

        let text = blocks.compactMap(block).joined(separator: "\n\n").trimmingCharacters(in: .whitespacesAndNewlines)

        return text.isEmpty ? nil : text
    }

    static func clean(_ text: String) -> String {
        let marks = CharacterSet(charactersIn: "*~`")
        let words = text.components(separatedBy: " ").map { word -> String in
            word.range(of: #"^[("'\[]*[a-zA-Z][a-zA-Z0-9+.-]*://\S*"#, options: .regularExpression) != nil ? "a link" : word
        }

        return String(String.UnicodeScalarView(words.joined(separator: " ").unicodeScalars.filter { !marks.contains($0) }))
    }

    private static func block(_ block: RichBlock) -> String? {
        let text: String

        switch block {
        case .paragraph(let spans), .heading(_, let spans): text = spans.map(\.text).joined()
        case .code, .rule: return nil
        case .quote(let blocks): text = blocks.compactMap(Self.block).joined(separator: "\n")
        case .list(_, _, let items): text = items.map { $0.blocks.compactMap(Self.block).joined(separator: "\n") }.joined(separator: "\n")
        case .table(_, let header, let rows): text = ([header] + rows).map { $0.map { $0.spans.map(\.text).joined() }.joined(separator: ", ") }.joined(separator: "\n")
        }

        let spoken = clean(text).trimmingCharacters(in: .whitespacesAndNewlines)

        return spoken.isEmpty ? nil : spoken
    }
}
