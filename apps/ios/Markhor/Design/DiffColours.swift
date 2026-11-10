import SwiftUI

/* dark values match the web alternate */
enum DiffColours: String, CaseIterable {
    case standard, blueOrange

    private static let key = "markhor.diffColours"

    static var current: DiffColours {
        get { DiffColours(rawValue: UserDefaults.standard.string(forKey: key) ?? "") ?? .standard }
        set { UserDefaults.standard.set(newValue.rawValue, forKey: key) }
    }

    var title: String {
        self == .standard ? "Green and red" : "Blue and orange"
    }

    /* nil keeps the theme colour */
    var addHex: UInt32? {
        self == .blueOrange ? 0x4C8DFF : nil
    }

    var removeHex: UInt32? {
        self == .blueOrange ? 0xF0A030 : nil
    }

    var addLightHex: UInt32? {
        self == .blueOrange ? 0x0A3F94 : nil
    }

    var removeLightHex: UInt32? {
        self == .blueOrange ? 0x6B3500 : nil
    }

    var add: Color {
        Self.resolve(dark: addHex, light: addLightHex, theme: \.done)
    }

    var remove: Color {
        Self.resolve(dark: removeHex, light: removeLightHex, theme: \.failed)
    }

    private static func resolve(dark: UInt32?, light: UInt32?, theme: KeyPath<R4Palette, UInt32>) -> Color {
        guard let dark, let light else {
            return Color.r4(theme)
        }

        return Color(uiColor: UIColor { traits in
            let ground = traits.userInterfaceStyle == .dark ? R4Theme.darkPalette.ground : R4Theme.lightPalette.ground

            return UIColor(hex: DiffContrast.isLight(ground) ? light : dark)
        })
    }
}

enum DiffContrast {
    static func isLight(_ ground: UInt32) -> Bool {
        luminance(ground) > 0.2
    }

    static func luminance(_ rgb: UInt32) -> Double {
        func channel(_ shift: UInt32) -> Double {
            let value = Double((rgb >> shift) & 0xFF) / 255

            return value <= 0.03928 ? value / 12.92 : pow((value + 0.055) / 1.055, 2.4)
        }

        return 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }

    static func blend(_ fg: UInt32, _ bg: UInt32, alpha: Double) -> UInt32 {
        [16, 8, 0].reduce(0) { acc, shift in
            let mixed = (Double((fg >> UInt32(shift)) & 0xFF) * alpha + Double((bg >> UInt32(shift)) & 0xFF) * (1 - alpha)).rounded()

            return acc | (UInt32(mixed) << UInt32(shift))
        }
    }

    /* text colour over its own 12% tint on ground */
    static func tintContrast(text: UInt32, ground: UInt32) -> Double {
        let bright = luminance(text)
        let tinted = luminance(blend(text, ground, alpha: 0.12))

        return (max(bright, tinted) + 0.05) / (min(bright, tinted) + 0.05)
    }
}
