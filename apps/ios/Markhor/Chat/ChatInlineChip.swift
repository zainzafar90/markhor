import UIKit

/* inline code chip: marker, tint and contrast */
enum ChatInlineChip {
    static let key = NSAttributedString.Key("markhor.inlineChip")
    static let sidePad: CGFloat = 3
    static let tintShare = 0.1

    /* accent mixed into the page background, as the web does */
    static func fill(accent: UInt32, ground: UInt32, share: Double = tintShare) -> UInt32 {
        func channel(_ shift: UInt32) -> UInt32 {
            let top = Double((accent >> shift) & 0xFF)
            let base = Double((ground >> shift) & 0xFF)

            return UInt32((top * share + base * (1 - share)).rounded()) << shift
        }

        return channel(16) | channel(8) | channel(0)
    }

    static func contrast(_ first: UInt32, _ second: UInt32) -> Double {
        let high = max(luminance(first), luminance(second))
        let low = min(luminance(first), luminance(second))

        return (high + 0.05) / (low + 0.05)
    }

    /* accent nudged toward body text until it reads on the chip */
    static func textColour(_ palette: R4Palette, minimum: Double = 4.5) -> UInt32 {
        let chip = fill(accent: palette.accent, ground: palette.ground)

        for step in 0...20 {
            let mixed = fill(accent: palette.text, ground: palette.accent, share: Double(step) / 20)

            if contrast(mixed, chip) >= minimum {
                return mixed
            }
        }

        return palette.text
    }

    private static func palette(_ traits: UITraitCollection) -> R4Palette {
        traits.userInterfaceStyle == .dark ? R4Theme.darkPalette : R4Theme.lightPalette
    }

    static let fillColor = UIColor { traits in
        let palette = palette(traits)

        return UIColor(hex: fill(accent: palette.accent, ground: palette.ground))
    }

    static let textColor = UIColor { traits in UIColor(hex: textColour(palette(traits))) }

    /* kern on a run's last glyph keeps the padding in the layout */
    static func padded(_ text: NSMutableAttributedString, chips: [NSRange]) {
        for range in chips where range.length > 0 {
            text.addAttribute(.kern, value: sidePad, range: NSRange(location: range.upperBound - 1, length: 1))

            if range.location > 0 {
                text.addAttribute(.kern, value: sidePad, range: NSRange(location: range.location - 1, length: 1))
            }
        }
    }

    private static func luminance(_ hex: UInt32) -> Double {
        func linear(_ shift: UInt32) -> Double {
            let value = Double((hex >> shift) & 0xFF) / 255

            return value <= 0.03928 ? value / 12.92 : pow((value + 0.055) / 1.055, 2.4)
        }

        return 0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
    }
}
