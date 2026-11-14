import UIKit

/* draws the chip behind marked runs; text layout is untouched */
final class ChatChipLayoutManager: NSLayoutManager {
    override func drawBackground(forGlyphRange glyphsToShow: NSRange, at origin: CGPoint) {
        super.drawBackground(forGlyphRange: glyphsToShow, at: origin)

        guard let storage = textStorage else {
            return
        }

        let characters = characterRange(forGlyphRange: glyphsToShow, actualGlyphRange: nil)

        storage.enumerateAttribute(ChatInlineChip.key, in: characters) { value, run, _ in
            guard value as? Bool == true else {
                return
            }

            let font = storage.attribute(.font, at: run.location, effectiveRange: nil) as? UIFont
            let glyphs = glyphRange(forCharacterRange: run, actualCharacterRange: nil)

            ChatInlineChip.fillColor.setFill()
            enumerateLineFragments(forGlyphRange: glyphs) { line, _, _, lineGlyphs, _ in
                let piece = NSIntersectionRange(glyphs, lineGlyphs)

                guard piece.length > 0, let rect = self.chipRect(piece, line: line, font: font, glyphs: glyphs) else {
                    return
                }

                let chip = rect.offsetBy(dx: origin.x, dy: origin.y)

                UIBezierPath(roundedRect: chip, cornerRadius: min(R4Theme.radii.chip, chip.height / 2)).fill()
            }
        }
    }

    /* height follows the mono font, not the 26 pt line */
    private func chipRect(_ piece: NSRange, line: CGRect, font: UIFont?, glyphs: NSRange) -> CGRect? {
        guard let font, let container = textContainer(forGlyphAt: piece.location, effectiveRange: nil) else {
            return nil
        }

        let bounds = boundingRect(forGlyphRange: piece, in: container)
        let baseline = line.minY + location(forGlyphAt: piece.location).y
        let pad = ChatInlineChip.sidePad
        let top = baseline - font.ascender - 2
        let height = font.ascender - font.descender + 4
        let startsRun = piece.location == glyphs.location
        let left = bounds.minX - (startsRun ? min(pad, bounds.minX) : 0)

        return CGRect(x: left, y: top, width: bounds.maxX - left, height: height)
    }
}
