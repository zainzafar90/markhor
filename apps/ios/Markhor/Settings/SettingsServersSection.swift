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
        HStack {
            Text(server.name).font(.r4(16)).lineLimit(1).truncationMode(.middle)
            Spacer()
            Text(server.connection.word).font(.r4Mono(14)).foregroundStyle(Color.r4(\.muted))
            Image.lucide(.chevronRight).resizable().frame(width: 14, height: 14)
        }
        .padding(14)
        .foregroundStyle(Color.r4(\.text))
        .accessibilityElement(children: .combine)
    }
}
