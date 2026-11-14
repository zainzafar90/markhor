import UIKit

/* step text with mark and chevron after it */
enum ChatStepTail {
    static let gap: CGFloat = 6
    static let chevronSide: CGFloat = 12

    static func attributed(_ text: String, font: UIFont, failed: Bool, open: Bool) -> NSAttributedString {
        let out = NSMutableAttributedString(string: text, attributes: [.font: font, .foregroundColor: UIColor.r4(\.muted)])

        if failed {
            gapAfterLast(out)
            out.append(NSAttributedString(string: "\u{00D7}", attributes: [
                .font: R4Font.mono(14, .regular, style: .subheadline), .foregroundColor: UIColor.r4(\.failed),
            ]))
        }

        out.append(NSAttributedString(string: "\u{2060}", attributes: [.font: font]))
        gapAfterLast(out)
        out.append(chevron(open: open, font: font))

        return out
    }

    /* shorten text until the tail fits */
    static func fitted(_ text: String, font: UIFont, failed: Bool, open: Bool, width: CGFloat, lines: Int) -> NSAttributedString {
        let full = attributed(text, font: font, failed: failed, open: open)

        guard width > 0, lineCount(full, width: width, font: font) > lines else {
            return full
        }

        let chars = Array(text)
        var low = 0
        var high = chars.count

        while low < high {
            let mid = (low + high + 1) / 2
            let candidate = attributed(String(chars[..<mid]).trimmingCharacters(in: .whitespaces) + "\u{2026}", font: font, failed: failed, open: open)

            if lineCount(candidate, width: width, font: font) <= lines {
                low = mid
            } else {
                high = mid - 1
            }
        }

        return attributed(String(chars[..<low]).trimmingCharacters(in: .whitespaces) + "\u{2026}", font: font, failed: failed, open: open)
    }

    static func lineCount(_ text: NSAttributedString, width: CGFloat, font: UIFont) -> Int {
        let rect = text.boundingRect(with: CGSize(width: width, height: .greatestFiniteMagnitude), options: .usesLineFragmentOrigin, context: nil)

        return Int((rect.height / font.lineHeight).rounded())
    }

    private static func gapAfterLast(_ text: NSMutableAttributedString) {
        guard text.length > 0 else {
            return
        }

        text.addAttribute(.kern, value: gap, range: NSRange(location: text.length - 1, length: 1))
    }

    private static func chevron(open: Bool, font: UIFont) -> NSAttributedString {
        let attachment = NSTextAttachment()
        let source = open ? LucideIcon.chevronDown : LucideIcon.chevronRight

        attachment.image = source.image.withTintColor(UIColor.r4(\.faint).resolvedColor(with: .current), renderingMode: .alwaysOriginal)
        attachment.bounds = CGRect(x: 0, y: (font.capHeight - chevronSide) / 2, width: chevronSide, height: chevronSide)

        return NSAttributedString(attachment: attachment)
    }
}
