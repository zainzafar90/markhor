import UIKit

struct ChatRichStyle {
    var size: CGFloat = 17
    var color: UIColor = .r4(\.text)
    var weight: UIFont.Weight = .regular
    var lineHeight: CGFloat = 26

    static let body = ChatRichStyle()
    static let reasoning = ChatRichStyle(size: 14, color: .r4(\.muted), lineHeight: 20)

    static func heading(level: UInt8) -> ChatRichStyle {
        switch level {
        case 1: ChatRichStyle(size: 22, weight: .semibold, lineHeight: 30)
        case 2: ChatRichStyle(size: 19, weight: .semibold, lineHeight: 27)
        default: ChatRichStyle(size: 18, weight: .semibold, lineHeight: 27)
        }
    }

    private var scale: CGFloat {
        ChatTextSize.current.factor
    }

    var font: UIFont {
        R4Font.ui(size * scale, weight)
    }

    var mono: UIFont {
        ChatCodeFont.current.font(size * 0.9 * scale)
    }

    func paragraph(indent: CGFloat = 0, hanging: CGFloat = 0) -> NSParagraphStyle {
        let style = NSMutableParagraphStyle()

        style.minimumLineHeight = lineHeight * scale
        style.maximumLineHeight = lineHeight * scale
        style.firstLineHeadIndent = indent
        style.headIndent = indent + hanging

        if hanging > 0 {
            style.tabStops = [NSTextTab(textAlignment: .left, location: indent + hanging)]
        }

        return style
    }
}

extension UIFont {
    func adding(_ traits: UIFontDescriptor.SymbolicTraits) -> UIFont {
        let merged = fontDescriptor.symbolicTraits.union(traits)

        guard let descriptor = fontDescriptor.withSymbolicTraits(merged) else {
            return self
        }

        return UIFont(descriptor: descriptor, size: 0)
    }
}
