import SwiftUI

/* same blue and orange as the web alternate */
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

    var add: Color {
        addHex.map { Color(UIColor(hex: $0)) } ?? Color.r4(\.done)
    }

    var remove: Color {
        removeHex.map { Color(UIColor(hex: $0)) } ?? Color.r4(\.failed)
    }
}
