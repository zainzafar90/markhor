import Foundation

/* the choices match the web settings */
enum ShelveAfter: String, CaseIterable {
    case day = "1", threeDays = "3", week = "7", fortnight = "14", never

    var title: String {
        switch self {
        case .day: "1 day"
        case .threeDays: "3 days"
        case .week: "7 days"
        case .fortnight: "14 days"
        case .never: "Never"
        }
    }

    var days: UInt32? {
        self == .never ? nil : UInt32(rawValue)
    }

    init?(days: UInt32?) {
        guard let match = Self.allCases.first(where: { $0.days == days }) else {
            return nil
        }

        self = match
    }
}

/* first paint of the server's choices; core decides who shelves */
enum ShelfPrefs {
    private static let afterKey = "markhor.shelve.after"
    private static let openPrsKey = "markhor.shelve.keepOpenPrs"
    private static let legacyKeptKey = "markhor.shelve.kept"

    /* app model passes the rule on */
    static var onChange: ((ShelfRule) -> Void)?

    static var after: ShelveAfter {
        ShelveAfter(rawValue: UserDefaults.standard.string(forKey: afterKey) ?? "") ?? .threeDays
    }

    static var keepOpenPrs: Bool {
        UserDefaults.standard.object(forKey: openPrsKey) as? Bool ?? true
    }

    static var rule: ShelfRule {
        ShelfRule(afterDays: after.days, keepOpenPrs: keepOpenPrs)
    }

    /* one write and one change for a whole rule, none for a repeat */
    static func apply(_ next: ShelfRule) {
        guard next != rule, let choice = ShelveAfter(days: next.afterDays) else {
            return
        }

        UserDefaults.standard.set(choice.rawValue, forKey: afterKey)
        UserDefaults.standard.set(next.keepOpenPrs, forKey: openPrsKey)
        onChange?(rule)
    }

    /* marks made on this phone before the server kept them */
    static var legacyKept: [String] {
        UserDefaults.standard.stringArray(forKey: legacyKeptKey) ?? []
    }

    static func forget(legacyKept handled: [String]) {
        let left = legacyKept.filter { !handled.contains($0) }

        if left.isEmpty {
            UserDefaults.standard.removeObject(forKey: legacyKeptKey)
        } else {
            UserDefaults.standard.set(left, forKey: legacyKeptKey)
        }
    }
}
