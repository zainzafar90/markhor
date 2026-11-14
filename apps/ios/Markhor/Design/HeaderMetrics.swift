import UIKit

/* every header size lives here */
enum HeaderMetrics {
    static let glyphPoints: CGFloat = 15
    static let pillHeight: CGFloat = 32
    static let centreSpacing: CGFloat = 36
    static let endPadding: CGFloat = 4
    static let hitHeight: CGFloat = 44
    static let hitWidth: CGFloat = 36
    static let markDiameter: CGFloat = 9
    static let markGap: CGFloat = 6
    static let markLargest: CGFloat = 11

    static let weight = UIImage.SymbolWeight.regular
    static let configuration = UIImage.SymbolConfiguration(pointSize: glyphPoints, weight: weight)

    static func pillWidth(actions: Int) -> CGFloat {
        CGFloat(actions) * centreSpacing + 2 * endPadding
    }

    /* edge to first and last glyph centre */
    static func pillInsets(actions: Int) -> (leading: CGFloat, trailing: CGFloat) {
        let inset = (pillWidth(actions: actions) - CGFloat(actions - 1) * centreSpacing) / 2

        return (inset, inset)
    }

    static func markSize(for category: UIContentSizeCategory) -> CGFloat {
        let scaled = UIFontMetrics.default.scaledValue(
            for: markDiameter, compatibleWith: UITraitCollection(preferredContentSizeCategory: category)
        )

        return min(scaled.rounded(), markLargest)
    }

    /* shift from line-box centre to cap-height centre */
    static func capCentreShift(of font: UIFont) -> CGFloat {
        (font.ascender + font.descender - font.capHeight) / 2
    }
}
