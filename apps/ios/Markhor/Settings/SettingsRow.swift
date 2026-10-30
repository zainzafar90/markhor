import SwiftUI

struct SettingsRow: View {
    let label: String
    let value: String

    var body: some View {
        HStack {
            Text(label).font(.r4(16)).foregroundStyle(Color.r4(\.text))
            Spacer()
            Text(value).font(.r4Mono(14)).foregroundStyle(Color.r4(\.muted)).lineLimit(1).truncationMode(.middle)
        }
        .padding(14)
        .accessibilityElement(children: .combine)
    }
}
