import SwiftUI

struct NewChatSheet: View {
    @StateObject var viewModel: NewChatViewModel
    let close: () -> Void
    @State private var picking = false
    @State private var fixturePicked = false
    @FocusState private var focused: Bool

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: 18) {
                header
                content
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 16)
            .padding(.top, 12)
            .background(Color.r4(\.ground).ignoresSafeArea())
            .toolbar(.hidden, for: .navigationBar)
            .navigationDestination(isPresented: $picking) {
                NewChatProjectPicker(viewModel: viewModel, done: { picking = false })
            }
        }
        .task {
            await viewModel.start()

            if viewModel.fixture == "new-chat-picker", !fixturePicked {
                fixturePicked = true
                picking = true
            }
        }
    }

    private var header: some View {
        HStack {
            Text("New chat").font(.r4(24, .semibold)).foregroundStyle(Color.r4(\.text))
            Spacer()
            Button("Cancel", action: close).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
        }
    }

    @ViewBuilder
    private var content: some View {
        switch viewModel.load {
        case .loading:
            Text("Loading projects…").font(.r4(15)).foregroundStyle(Color.r4(\.muted))
        case .failed(let message):
            Text(message).font(.r4(15)).foregroundStyle(Color.r4(\.failed))
        case .ready:
            form
        }
    }

    private var form: some View {
        VStack(alignment: .leading, spacing: 18) {
            label("Project")
            projectRow
            if viewModel.agents.count > 1 {
                label("Agent")
                NewChatAgentChips(agents: viewModel.agents, selected: $viewModel.agent)
            }
            label("First message")
            NewChatField(text: $viewModel.text, focused: $focused)
            if let error = viewModel.error {
                Text(error).font(.r4(14)).foregroundStyle(Color.r4(\.failed)).accessibilityIdentifier("new-chat-error")
            }
            Button(viewModel.starting ? "Starting…" : "Start") { Task { await viewModel.create() } }
                .buttonStyle(R4ButtonStyle(kind: .primary))
                .disabled(!viewModel.canStart)
                .accessibilityIdentifier("new-chat-start")
        }
    }

    private var projectRow: some View {
        Button {
            focused = false
            picking = true
        } label: {
            HStack(spacing: 10) {
                Circle().fill(Color(uiColor: DeckProjectColor.color(for: viewModel.projectId))).frame(width: 8, height: 8)
                Text(viewModel.project?.name ?? "No project").font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
                if let path = viewModel.project?.pathLabel, !path.isEmpty {
                    Text(path).font(.r4Mono(13)).foregroundStyle(Color.r4(\.faint)).lineLimit(1)
                }
                Spacer(minLength: 0)
                Image.lucide(.chevronRight).resizable().frame(width: 14, height: 14).foregroundStyle(Color.r4(\.muted))
            }
            .padding(14)
            .r4Panel()
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("new-chat-project")
    }

    private func label(_ text: String) -> some View {
        Text(text).font(.r4(13, .medium)).foregroundStyle(Color.r4(\.muted))
    }
}
