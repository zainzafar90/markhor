import SwiftUI

struct NewChatSheet: View {
    @StateObject var viewModel: NewChatViewModel
    let close: () -> Void
    @State private var picking = false
    @State private var fixturePicked = false
    @FocusState private var focused: Bool

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Spacer()
                R4HeaderButton(title: "Cancel", action: close)
            }
            Spacer(minLength: 16)
            Text("What should we work on?")
                .font(.r4(26, .semibold))
                .foregroundStyle(Color.r4(\.text))
                .multilineTextAlignment(.center)
            Spacer(minLength: 16)
            problem
            NewChatComposer(viewModel: viewModel, focused: $focused, pickProject: pickProject)
        }
        .padding(.horizontal, 12)
        .padding(.top, 12)
        .padding(.bottom, 8)
        .tint(Color.r4(\.text))
        .background(Color.r4(\.ground).ignoresSafeArea())
        .sheet(isPresented: $picking, onDismiss: { focused = true }) {
            NavigationStack {
                NewChatProjectPicker(viewModel: viewModel, done: { picking = false })
            }
            .presentationBackground(Color.r4(\.ground))
            .presentationDragIndicator(.visible)
        }
        .alert("This branch may be out of date", isPresented: noteShown) {
            Button("OK") { viewModel.openCreated() }
        } message: {
            Text(viewModel.baseNote ?? "")
        }
        .onDisappear { viewModel.leave() }
        .task(id: viewModel.serverId) {
            await viewModel.awaitAgents()
        }
        .task {
            focused = true
            await viewModel.start()

            if viewModel.fixture == "new-chat-picker", !fixturePicked {
                fixturePicked = true
                pickProject()
            }
        }
    }

    private var noteShown: Binding<Bool> {
        Binding(get: { viewModel.baseNote != nil }, set: { _ in })
    }

    @ViewBuilder
    private var problem: some View {
        if case .failed(let message) = viewModel.load {
            notice(message)
        } else if let error = viewModel.error {
            notice(error)
        }
    }

    private func notice(_ text: String) -> some View {
        Text(text)
            .font(.r4(14))
            .foregroundStyle(Color.r4(\.failed))
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 6)
            .padding(.bottom, 10)
            .accessibilityIdentifier("new-chat-error")
    }

    private func pickProject() {
        Haptics.tick()
        focused = false
        picking = true
    }
}
