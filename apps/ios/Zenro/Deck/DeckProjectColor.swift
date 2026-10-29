import UIKit

/* a stable palette slot per project id */
enum DeckProjectColor {
    static func color(for projectId: String?) -> UIColor {
        guard let projectId else {
            return .r4(\.faint)
        }

        let slot = projectId.utf8.reduce(UInt32(2_166_136_261)) { ($0 ^ UInt32($1)) &* 16_777_619 }
        let colors = R4.projectColors

        return UIColor(hex: colors[Int(slot % UInt32(colors.count))])
    }
}
