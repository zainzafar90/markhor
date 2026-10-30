import Foundation
import os

/* copies zenro.* settings to markhor.* once; old keys stay for rollback */
enum LegacyDefaults {
    private static let names = ["theme", "roundness", "haptics"]

    static func migrate(_ defaults: UserDefaults = .standard) {
        for name in names {
            let current = "markhor.\(name)"

            if defaults.object(forKey: current) == nil, let old = defaults.object(forKey: "zenro.\(name)") {
                defaults.set(old, forKey: current)
            }
        }
    }
}

/* run with -selftest; logs one pass or fail line */
enum LegacyDefaultsSelfTest {
    private static let log = Logger(subsystem: "local.zenro.mobile", category: "selftest")

    static func run() {
        let suite = "local.markhor.selftest.legacy-defaults"
        guard let defaults = UserDefaults(suiteName: suite) else {
            log.error("legacy defaults selftest FAIL suite")
            return
        }

        defaults.removePersistentDomain(forName: suite)
        defaults.set("dusk", forKey: "zenro.theme")
        defaults.set(false, forKey: "zenro.haptics")
        defaults.set("round", forKey: "zenro.roundness")
        defaults.set("sharp", forKey: "markhor.roundness")
        LegacyDefaults.migrate(defaults)

        let passed = defaults.string(forKey: "markhor.theme") == "dusk"
            && defaults.object(forKey: "markhor.haptics") as? Bool == false
            && defaults.string(forKey: "markhor.roundness") == "sharp"
        defaults.removePersistentDomain(forName: suite)

        if passed {
            log.notice("legacy defaults selftest pass")
        } else {
            log.error("legacy defaults selftest FAIL")
        }
    }
}
