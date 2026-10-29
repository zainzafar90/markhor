import SwiftUI

/* LC2 names; the full texts live in THIRD_PARTY_NOTICES.md */
struct LicencesView: View {
    private let entries: [(name: String, licence: String)] = [
        ("Zeron", "MIT, \u{00A9} 2026 Wing"),
        ("IBM Plex", "SIL OFL 1.1"),
        ("Lucide", "ISC"),
        ("UniFFI", "MPL-2.0"),
        ("Rust crates", "See THIRD_PARTY_NOTICES.md"),
    ]

    var body: some View {
        ScrollView {
            VStack(spacing: 0) {
                ForEach(entries, id: \.name) { entry in
                    SettingsRow(label: entry.name, value: entry.licence)
                    if entry.name != entries.last?.name {
                        RowDivider()
                    }
                }
            }
            .r4Panel()
            .padding(16)
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .navigationTitle("Licences")
        .navigationBarTitleDisplayMode(.inline)
    }
}
