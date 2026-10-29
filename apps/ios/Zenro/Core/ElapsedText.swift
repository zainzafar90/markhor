import Foundation

/* "now", "4m", "2h", "3d" from epoch milliseconds */
enum ElapsedText {
    static func short(sinceMs: Int64, nowMs: Int64) -> String {
        let seconds = max(0, (nowMs - sinceMs) / 1000)

        switch seconds {
        case ..<60: return "now"
        case ..<3600: return "\(seconds / 60)m"
        case ..<86_400: return "\(seconds / 3600)h"
        default: return "\(seconds / 86_400)d"
        }
    }

    static func now() -> Int64 {
        Int64(Date().timeIntervalSince1970 * 1000)
    }
}
