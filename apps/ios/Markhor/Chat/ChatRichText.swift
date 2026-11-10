import UIKit

/* links keep only safe schemes (X7) */
enum ChatRichText {
    static func inline(_ spans: [InlineSpan], style: ChatRichStyle, indent: CGFloat = 0, hanging: CGFloat = 0) -> NSAttributedString {
        let result = NSMutableAttributedString()
        let paragraph = style.paragraph(indent: indent, hanging: hanging)

        for span in spans {
            result.append(NSAttributedString(string: span.text, attributes: attributes(span, style, paragraph)))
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
