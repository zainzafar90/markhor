import UIKit

/* every floating chrome size lives here */
enum GlassMetrics {
    static let pieceHeight: CGFloat = 44
    static let pieceLargest: CGFloat = 72
    static let edgeInset: CGFloat = 12
    static let pieceGap: CGFloat = 8
    static let topGap: CGFloat = 6
    static let bottomGap: CGFloat = 8
    static let cardRadius: CGFloat = 26
    static let composerButton: CGFloat = 40
    static let titleMin: CGFloat = 120
    static let titleMax: CGFloat = 360
    static let hairlineAlpha: CGFloat = 0.55
    static let tintAlpha: CGFloat = 0.7

    /* grows with Dynamic Type, capped */
    static func pieceHeight(for category: UIContentSizeCategory) -> CGFloat {
        let scaled = UIFontMetrics.default.scaledValue(
            for: pieceHeight, compatibleWith: UITraitCollection(preferredContentSizeCategory: category)
        )

        return min(scaled.rounded(), pieceLargest)
    }

    static func headerHeight(for category: UIContentSizeCategory) -> CGFloat {
        topGap + pieceHeight(for: category) + bottomGap
    }

    /* fills the free span, never past the max or under the min */
    static func titleWidth(available: CGFloat) -> CGFloat {
        guard available > titleMin else {
            return max(available, 0)
        }

        return min(available, titleMax)
    }

    /* the flag lets screenshots show the fallback */
    static var reducesTransparency: Bool {
        UIAccessibility.isReduceTransparencyEnabled || LaunchOptions.current.solidChrome
    }

    static func usesBlur(reduceTransparency: Bool) -> Bool {
        !reduceTransparency
    }

    static func lineAlpha(highContrast: Bool) -> CGFloat {
        highContrast ? 1 : hairlineAlpha
    }
}
