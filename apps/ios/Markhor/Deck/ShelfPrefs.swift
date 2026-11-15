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
}

/* kept on phone; core decides who shelves */
enum ShelfPrefs {
    private static let afterKey = "markhor.shelve.after"
    private static let openPrsKey = "markhor.shelve.keepOpenPrs"
    private static let keptKey = "markhor.shelve.kept"

    /* app model passes the rule on */
    static var onChange: ((ShelfRule) -> Void)?

    static var after: ShelveAfter {
        get { ShelveAfter(rawValue: UserDefaults.standard.string(forKey: afterKey) ?? "") ?? .threeDays }
        set { save { UserDefaults.standard.set(newValue.rawValue, forKey: afterKey) } }
    }

    static var keepOpenPrs: Bool {
        get { UserDefaults.standard.object(forKey: openPrsKey) as? Bool ?? true }
        set { save { UserDefaults.standard.set(newValue, forKey: openPrsKey) } }
    }

    static var kept: Set<String> {
        Set(UserDefaults.standard.stringArray(forKey: keptKey) ?? [])
    }

    static func toggleKept(_ id: String) {
        var next = kept

        if !next.insert(id).inserted {
            next.remove(id)
        }

        save { UserDefaults.standard.set(next.sorted(), forKey: keptKey) }
    }

    static var rule: ShelfRule {
        ShelfRule(afterDays: after.days, keepOpenPrs: keepOpenPrs, keptChats: kept.sorted())
    }

    private static func save(_ write: () -> Void) {
        write()
        onChange?(rule)
    }
}
