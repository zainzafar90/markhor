import UIKit

enum ThemeChoice: String, CaseIterable {
    case system
    case night
    case paper
    case dusk
    case mocha, latte, tokyoNight, tokyoDay, dracula, githubDark, githubLight

    var title: String {
        switch self {
        case .mocha: "Catppuccin Mocha"
        case .latte: "Catppuccin Latte"
        case .tokyoNight: "Tokyo Night"
        case .tokyoDay: "Tokyo Day"
        case .githubDark: "GitHub Dark"
        case .githubLight: "GitHub Light"
        default: rawValue.capitalized
        }
    }

    var palette: (dark: R4Palette, light: R4Palette) {
        switch self {
        case .system, .night, .paper: (R4.night, R4.paper)
        case .dusk: (R4.dusk, R4.paper)
        case .mocha: (R4.mocha, R4.mocha)
        case .latte: (R4.latte, R4.latte)
        case .tokyoNight: (R4.tokyoNight, R4.tokyoNight)
        case .tokyoDay: (R4.tokyoDay, R4.tokyoDay)
        case .dracula: (R4.dracula, R4.dracula)
        case .githubDark: (R4.githubDark, R4.githubDark)
        case .githubLight: (R4.githubLight, R4.githubLight)
        }
    }

    var style: UIUserInterfaceStyle {
        switch self {
        case .system: .unspecified
        case .night, .dusk, .mocha, .tokyoNight, .dracula, .githubDark: .dark
        case .paper, .latte, .tokyoDay, .githubLight: .light
        }
    }
}

enum RoundnessChoice: String, CaseIterable {
    case sharp
    case soft
    case round

    var title: String {
        rawValue.capitalized
    }
}

enum R4Theme {
    static let didChange = Notification.Name("markhor.theme.didChange")
    private static let themeKey = "markhor.theme"
    private static let roundnessKey = "markhor.roundness"

    static var theme: ThemeChoice {
        get { ThemeChoice(rawValue: UserDefaults.standard.string(forKey: themeKey) ?? "") ?? .system }
        set { store(newValue.rawValue, themeKey) }
    }

    static var roundness: RoundnessChoice {
        get { RoundnessChoice(rawValue: UserDefaults.standard.string(forKey: roundnessKey) ?? "") ?? .soft }
        set { store(newValue.rawValue, roundnessKey) }
    }

    static var darkPalette: R4Palette {
        theme.palette.dark
    }

    static var lightPalette: R4Palette {
        theme.palette.light
    }

    static var radii: R4Radii {
        switch roundness {
        case .sharp: R4.sharp
        case .soft: R4.soft
        case .round: R4.round
        }
    }

    static var interfaceStyle: UIUserInterfaceStyle {
        theme.style
    }

    private static func store(_ value: String, _ key: String) {
        UserDefaults.standard.set(value, forKey: key)
        NotificationCenter.default.post(name: didChange, object: nil)
    }
}
