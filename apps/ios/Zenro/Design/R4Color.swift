import SwiftUI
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

    /* night or dusk in dark mode, paper in light */
    static func r4(_ role: KeyPath<R4Palette, UInt32>) -> UIColor {
        UIColor { traits in
            let palette = traits.userInterfaceStyle == .dark ? R4Theme.darkPalette : R4.paper
            return UIColor(hex: palette[keyPath: role])
        }
    }
}

extension Color {
    static func r4(_ role: KeyPath<R4Palette, UInt32>) -> Color {
        Color(uiColor: .r4(role))
    }
}
