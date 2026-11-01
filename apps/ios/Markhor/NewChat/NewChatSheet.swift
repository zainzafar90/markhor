import SwiftUI

struct NewChatSheet: View {
    @StateObject var viewModel: NewChatViewModel
    let close: () -> Void
    @State private var picking = false
    @State private var fixturePicked = false
    @FocusState private var focused: Bool

    var body: some View {
        NavigationStack {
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
            .toolbar(.hidden, for: .navigationBar)
            .navigationDestination(isPresented: $picking) {
                NewChatProjectPicker(viewModel: viewModel, done: { picking = false })
            }
        }
        .onChange(of: picking) { _, open in
            focusAfterPop(open: open)
        }
        .task {
            focused = true
            await viewModel.start()

            if viewModel.fixture == "new-chat-picker", !fixturePicked {
                fixturePicked = true
                picking = true
            }
        }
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

    /* focus set mid-pop is dropped */
    private func focusAfterPop(open: Bool) {
        guard !open else {
            focused = false
            return
        }

        Task {
            try? await Task.sleep(for: .milliseconds(450))
            focused = true
        }
    }

    private func pickProject() {
        Haptics.tick()
        picking = true
    }
}
