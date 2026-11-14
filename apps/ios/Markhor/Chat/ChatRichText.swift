import UIKit

/* links keep only safe schemes (X7) */
enum ChatRichText {
    /* chips: a text view draws the rounded tint; labels keep accent text */
    static func inline(_ spans: [InlineSpan], style: ChatRichStyle, indent: CGFloat = 0, hanging: CGFloat = 0, chips: Bool = true) -> NSAttributedString {
        let result = NSMutableAttributedString()
        let paragraph = style.paragraph(indent: indent, hanging: hanging)
        var chipRanges: [NSRange] = []

        for span in spans {
            let start = result.length

            result.append(NSAttributedString(string: span.text, attributes: attributes(span, style, paragraph)))

            if span.code {
                chipRanges.append(NSRange(location: start, length: result.length - start))
            }
        }

        if chips {
            chipRanges.forEach { result.addAttribute(ChatInlineChip.key, value: true, range: $0) }
            ChatInlineChip.padded(result, chips: chipRanges)
        }

        return result
    }

    static func isSafe(_ url: URL) -> Bool {
        if chatFileLink(target: url.relativeString) != nil {
            return true
        }

        guard let scheme = url.scheme?.lowercased() else {
            return false
        }

        return ["https", "http", "markhor"].contains(scheme)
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
            attributes[.foregroundColor] = ChatInlineChip.textColor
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
