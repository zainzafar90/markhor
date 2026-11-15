import SwiftUI

struct ChatProjectToolsActions {
    let load: () async throws -> Bool
    let set: (Bool) async -> String?
}

/* the switch stays dimmed until loaded, so the sheet never shifts */
struct ChatSettingsProjectTools: View {
    let actions: ChatProjectToolsActions
    @State private var on: Bool?
    @State private var problem: String?
    @State private var working = false

    static let note = "Off by default: Claude Code chats in this project use only Markhor's tools and start faster. On keeps your own MCP servers; a new chat's first message can start about 8 seconds slower."

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Project").font(.r4(15, .medium)).foregroundStyle(Color.r4(\.muted)).padding(.leading, 4)
            Toggle("Also load my own MCP servers", isOn: binding)
                .font(.r4(16))
                .tint(Color.r4(\.text))
                .foregroundStyle(Color.r4(\.text))
                .padding(.horizontal, 14)
                .frame(minHeight: 52)
                .disabled(on == nil || working)
                .r4Panel()

            Text(problem ?? Self.note)
                .font(.r4(13))
                .foregroundStyle(Color.r4(problem == nil ? \.muted : \.failed))
                .padding(.horizontal, 4)
        }
        .task { await refresh() }
    }

    private var binding: Binding<Bool> {
        Binding(get: { on ?? false }, set: { next in save(next) })
    }

    private func save(_ next: Bool) {
        working = true
        Task {
            problem = await actions.set(next)
            working = false
            await refresh()
        }
    }

    private func refresh() async {
        do {
            on = try await actions.load()
        } catch {
            CoreLog.failed("own-mcp", error)
            problem = userMessage(for: error)
        }
    }
}
