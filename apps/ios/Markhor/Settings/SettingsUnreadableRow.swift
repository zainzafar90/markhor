import SwiftUI

struct SettingsUnreadableRow: View {
    @ObservedObject var model: AppModel
    @State private var count: UInt32 = 0
    @State private var confirming = false
    @State private var notice: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if count > 0 {
                Button("Clear unreadable servers (\(count))") { confirming = true }
                    .font(.r4(16))
                    .foregroundStyle(Color.r4(\.failed))
            }
            if let notice {
                Text(notice).font(.r4(13)).foregroundStyle(Color.r4(\.failed))
            }
        }
        .padding(count > 0 || notice != nil ? 14 : 0)
        .onAppear(perform: refresh)
        .onChange(of: model.servers.count) { _ in refresh() }
        .confirmationDialog("Clear unreadable servers?", isPresented: $confirming, titleVisibility: .visible) {
            Button("Clear", role: .destructive, action: clear)
        } message: {
            Text("Their pairing and any unsent messages are dropped from this phone.")
        }
    }

    private func refresh() {
        count = model.fleet.unreadableServerCount()
    }

    private func clear() {
        do {
            _ = try model.fleet.clearUnreadableServers()
            notice = nil
        } catch {
            CoreLog.failed("clear-unreadable", error)
            notice = userMessage(for: error)
        }

        model.refreshServers()
        refresh()
    }
}
