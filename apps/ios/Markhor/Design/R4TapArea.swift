import SwiftUI

extension View {
    /* grows the touch area only; the drawn size stays */
    func r4TapArea(alignment: Alignment = .center) -> some View {
        frame(minWidth: TapArea.minimum, minHeight: TapArea.minimum, alignment: alignment)
            .contentShape(Rectangle())
    }
}

struct R4HeaderButton: View {
    let title: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Text(title)
                .font(.r4(16, .medium))
                .foregroundStyle(Color.r4(\.text))
                .r4TapArea(alignment: .trailing)
        }
    }
}
