import UIKit

/* span offsets are UTF-16, which is what NSString counts */
enum ChatCodeColour {
    static func spans(_ code: String, language: String?) -> [CodeSpan] {
        colourCode(text: code, language: language)
    }

    static func attributed(_ code: String, spans: [CodeSpan], font: UIFont) -> NSAttributedString {
        let text = NSMutableAttributedString(string: code, attributes: [
            .font: font,
            .foregroundColor: UIColor.r4(\.text),
        ])
        let length = (code as NSString).length

        for span in spans where span.start < span.end && Int(span.end) <= length {
            text.addAttribute(
                .foregroundColor,
                value: color(span.kind),
                range: NSRange(location: Int(span.start), length: Int(span.end - span.start))
            )
        }

        return text
    }

    private static func color(_ kind: CodeKind) -> UIColor {
        switch kind {
        case .keyword: .r4(\.accent)
        case .string, .added: .r4(\.done)
        case .comment: .r4(\.faint)
        case .number: .r4(\.needsYou)
        case .removed: .r4(\.failed)
        }
    }
}
