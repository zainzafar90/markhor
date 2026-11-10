import SwiftUI

struct ServerDetailView: View {
    @ObservedObject var model: AppModel
    let serverId: String
    @Environment(\.dismiss) private var dismiss
    @State private var confirming = false
    @State private var notice: String?

    private var server: ServerSummary? {
        model.servers.first { $0.id == serverId }
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                if let server {
                    VStack(spacing: 0) {
                        SettingsRow(label: "Address", value: server.host)
                        RowDivider()
                        HStack {
                            Text("Status").font(.r4(16)).foregroundStyle(Color.r4(\.text))
                            Spacer()
                            ServerStatusPill(connection: server.connection)
                        }
                        .padding(14)
                    }
                    .r4Panel()
                    NavigationLink {
                        ScheduleListView(model: model, serverId: serverId)
                    } label: {
                        HStack {
                            Text("Schedules").font(.r4(16)).foregroundStyle(Color.r4(\.text))
                            Spacer()
                            Image.lucide(.chevronRight).resizable().frame(width: 14, height: 14).foregroundStyle(Color.r4(\.faint))
                        }
                        .padding(14)
                    }
                    .r4Panel()
                    Button("Unpair") { confirming = true }
                        .buttonStyle(R4ButtonStyle(kind: .secondary))
                }
                if let notice {
                    Text(notice).font(.r4(13)).foregroundStyle(Color.r4(\.failed))
                }
            }
            .padding(16)
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
        .navigationTitle(server?.name ?? "Server")
        .navigationBarTitleDisplayMode(.inline)
        .confirmationDialog(
            "Unpair from \(server?.name ?? "this server")?", isPresented: $confirming, titleVisibility: .visible
        ) {
            Button("Unpair", role: .destructive, action: remove)
        } message: {
            Text("This removes this server's pairing and cached chats from this phone.")
        }
    }

    private func remove() {
        notice = model.remove(serverId: serverId)

        if notice == nil {
            dismiss()
        }
    }
}
