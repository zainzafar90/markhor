import SwiftUI
import UIKit

enum ProjectInitial {
    /* same fallback as Android */
    static func of(_ name: String?) -> String {
        guard let first = name?.trimmingCharacters(in: .whitespacesAndNewlines).first else {
            return "\u{00B7}"
        }

        return String(first).uppercased()
    }
}

struct ProjectMarkView: View {
    let projectId: String?
    let name: String?

    var body: some View {
        Text(ProjectInitial.of(name))
            .font(.r4(11, .medium))
            .foregroundStyle(Color(uiColor: UIColor(hex: R4.night.ground)))
            .frame(width: 16, height: 16)
            .background(Color(uiColor: DeckProjectColor.color(for: projectId)), in: RoundedRectangle(cornerRadius: 4))
            .accessibilityHidden(true)
    }
}
