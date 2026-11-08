import SwiftUI

struct LicencesView: View {
    private let text = LicencesView.readNotices()

    var body: some View {
        ScrollView {
            Text(text)
                .font(.r4Mono(12))
                .foregroundStyle(Color.r4(\.muted))
                .frame(maxWidth: .infinity, alignment: .leading)
                .textSelection(.enabled)
                .padding(20)
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .navigationTitle("Licences")
        .navigationBarTitleDisplayMode(.inline)
    }

    private static func readNotices() -> String {
        guard let url = Bundle.main.url(forResource: "THIRD_PARTY_NOTICES", withExtension: "md") else {
            return "Licence notices are missing from this build."
        }

        do {
            return try String(contentsOf: url, encoding: .utf8)
        } catch {
            NSLog("Licences: notices unreadable: %@", String(describing: type(of: error)))
            return "Licence notices could not be read."
        }
    }
}
