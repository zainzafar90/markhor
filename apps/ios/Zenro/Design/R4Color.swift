import UIKit

extension UIColor {
    convenience init(hex: UInt32) {
        self.init(
            red: CGFloat((hex >> 16) & 0xFF) / 255,
            green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255,
            alpha: 1
        )
    }

    /* night in dark mode, paper in light */
    static func r4(_ role: KeyPath<R4Palette, UInt32>) -> UIColor {
        UIColor { traits in
            let palette = traits.userInterfaceStyle == .dark ? R4.night : R4.paper
            return UIColor(hex: palette[keyPath: role])
        }
    }
}
