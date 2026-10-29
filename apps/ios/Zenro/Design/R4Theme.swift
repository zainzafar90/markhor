import UIKit

enum ThemeChoice: String, CaseIterable {
    case system
    case night
    case paper
    case dusk

    var title: String {
        rawValue.capitalized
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

/* the two stored appearance choices; views re-read on change */
enum R4Theme {
    static let didChange = Notification.Name("zenro.theme.didChange")
    private static let themeKey = "zenro.theme"
    private static let roundnessKey = "zenro.roundness"

    static var theme: ThemeChoice {
        get { ThemeChoice(rawValue: UserDefaults.standard.string(forKey: themeKey) ?? "") ?? .system }
        set { store(newValue.rawValue, themeKey) }
    }

    static var roundness: RoundnessChoice {
        get { RoundnessChoice(rawValue: UserDefaults.standard.string(forKey: roundnessKey) ?? "") ?? .soft }
        set { store(newValue.rawValue, roundnessKey) }
    }

    static var darkPalette: R4Palette {
        theme == .dusk ? R4.dusk : R4.night
    }

    static var radii: R4Radii {
        switch roundness {
        case .sharp: R4.sharp
        case .soft: R4.soft
        case .round: R4.round
        }
    }

    static var interfaceStyle: UIUserInterfaceStyle {
        switch theme {
        case .system: .unspecified
        case .night, .dusk: .dark
        case .paper: .light
        }
    }

    private static func store(_ value: String, _ key: String) {
        UserDefaults.standard.set(value, forKey: key)
        NotificationCenter.default.post(name: didChange, object: nil)
    }
}
