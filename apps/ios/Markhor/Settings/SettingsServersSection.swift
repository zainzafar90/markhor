import SwiftUI

struct SettingsServersSection: View {
    @ObservedObject var model: AppModel
    let add: () -> Void

    var body: some View {
        ForEach(model.servers, id: \.id) { server in
            NavigationLink {
                ServerDetailView(model: model, serverId: server.id)
            } label: {
                row(server)
            }
            RowDivider()
        }
        SettingsUnreadableRow(model: model)
        Button(action: add) {
            HStack {
                Text("Add server").font(.r4(16))
                Spacer()
                Image.lucide(.plus).resizable().frame(width: 16, height: 16)
            }
            .padding(14)
            .foregroundStyle(Color.r4(\.text))
        }
    }

    private func row(_ server: ServerSummary) -> some View {
        HStack(spacing: 10) {
            Image.lucide(server.icon).resizable().frame(width: 18, height: 18).foregroundStyle(Color.r4(\.muted))
            Text(server.name).font(.r4(16)).lineLimit(1).truncationMode(.middle)
            Spacer(minLength: 8)
            ServerStatusPill(connection: server.connection)
            Image.lucide(.chevronRight).resizable().frame(width: 14, height: 14)
        }
        .padding(14)
        .foregroundStyle(Color.r4(\.text))
        .accessibilityElement(children: .combine)
    }
}

/* the server sends no machine kind */
extension ServerSummary {
    var icon: LucideIcon {
        ServerMachineKind.of(name: name, host: host) == .laptop ? .laptop : .server
    }
}

struct ServerStatusPill: View {
    let connection: ConnectionState

    private var color: Color {
        Color(uiColor: connection.dot)
    }

    var body: some View {
        HStack(spacing: 6) {
            Circle().fill(color).frame(width: 6, height: 6)
            Text(connection.word).font(.r4(13, .medium))
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 5)
        .foregroundStyle(color)
        .background(color.opacity(0.14), in: Capsule())
    }
}
