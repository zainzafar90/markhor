import UIKit

/* rich blocks become attributed text; links keep only safe schemes (X7) */
enum ChatRichText {
    static func inline(_ spans: [InlineSpan], style: ChatRichStyle, indent: CGFloat = 0, hanging: CGFloat = 0) -> NSAttributedString {
        let result = NSMutableAttributedString()
        let paragraph = style.paragraph(indent: indent, hanging: hanging)

        for span in spans {
            result.append(NSAttributedString(string: span.text, attributes: attributes(span, style, paragraph)))
        }

        return result
    }

    static func list(_ ordered: Bool, start: UInt64?, items: [ListItem], style: ChatRichStyle, depth: Int = 0) -> NSAttributedString {
        let result = NSMutableAttributedString()
        let indent = CGFloat(depth) * 18

        for (offset, item) in items.enumerated() {
            if offset > 0 {
                result.append(NSAttributedString(string: "\n"))
            }

            result.append(line(item, marker: marker(ordered, start, offset, item), style: style, indent: indent))
            result.append(nested(item, style: style, depth: depth))
        }

        return result
    }

    static func isSafe(_ url: URL) -> Bool {
        guard let scheme = url.scheme?.lowercased() else {
            return false
        }

        return ["https", "http", "markhor", "zenro"].contains(scheme)
    }

    private static func marker(_ ordered: Bool, _ start: UInt64?, _ offset: Int, _ item: ListItem) -> String {
        if let checked = item.checked {
            return checked ? "\u{2611}" : "\u{2610}"
        }

        return ordered ? "\((start ?? 1) + UInt64(offset))." : "\u{2022}"
    }

    private static func line(_ item: ListItem, marker: String, style: ChatRichStyle, indent: CGFloat) -> NSAttributedString {
        let paragraph = style.paragraph(indent: indent, hanging: 22)
        let result = NSMutableAttributedString(
            string: "\(marker)\t", attributes: [.font: style.font, .foregroundColor: UIColor.r4(\.muted), .paragraphStyle: paragraph]
        )

        if case .paragraph(let spans)? = item.blocks.first {
            result.append(inline(spans, style: style, indent: indent, hanging: 22))
        }

        return result
    }

    private static func nested(_ item: ListItem, style: ChatRichStyle, depth: Int) -> NSAttributedString {
        let result = NSMutableAttributedString()

        for block in item.blocks.dropFirst() {
            result.append(NSAttributedString(string: "\n"))

            switch block {
            case .list(let ordered, let start, let items):
                result.append(list(ordered, start: start, items: items, style: style, depth: depth + 1))
            case .paragraph(let spans), .heading(_, let spans):
                result.append(inline(spans, style: style, indent: CGFloat(depth + 1) * 18 + 22))
            default:
                result.append(NSAttributedString(string: " "))
            }
        }

        return result
    }

    private static func attributes(_ span: InlineSpan, _ style: ChatRichStyle, _ paragraph: NSParagraphStyle) -> [NSAttributedString.Key: Any] {
        var traits = UIFontDescriptor.SymbolicTraits()
        var attributes: [NSAttributedString.Key: Any] = [.foregroundColor: style.color, .paragraphStyle: paragraph]

        if span.bold {
            traits.insert(.traitBold)
        }

        if span.italic {
            traits.insert(.traitItalic)
        }

        attributes[.font] = (span.code ? style.mono : style.font).adding(traits)

        if span.code {
            attributes[.backgroundColor] = UIColor.r4(\.raised)
        }

        if span.strike {
            attributes[.strikethroughStyle] = NSUnderlineStyle.single.rawValue
        }

        if let link = span.link.flatMap(URL.init(string:)), isSafe(link) {
            attributes[.link] = link
            attributes[.foregroundColor] = UIColor.r4(\.accent)
            attributes[.underlineStyle] = NSUnderlineStyle.single.rawValue
        }

        return attributes
    }
}
