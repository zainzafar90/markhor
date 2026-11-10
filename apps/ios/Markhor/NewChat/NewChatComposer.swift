import SwiftUI

struct NewChatComposer: View {
    @ObservedObject var viewModel: NewChatViewModel
    var focused: FocusState<Bool>.Binding
    let pickProject: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 4) {
                projectChip
                NewChatBranchMenu(choices: viewModel.choices)
            }
            VStack(alignment: .leading, spacing: 10) {
                if !viewModel.files.staged.isEmpty {
                    NewChatStagedStrip(staged: viewModel.files.staged, remove: viewModel.unstageFile)
                        .frame(height: 40)
                }
                TextField("Describe a task or ask a question", text: $viewModel.text, axis: .vertical)
                    .font(.r4(16))
                    .foregroundStyle(Color.r4(\.text))
                    .lineLimit(1...8)
                    .focused(focused)
                    .accessibilityIdentifier("new-chat-message")
                HStack {
                    attachButton
                    agentPill
                    NewChatModelMenu(choices: viewModel.choices)
                    Spacer()
                    sendButton
                }
            }
            .padding(14)
            .r4Panel()
        }
    }

    private var attachButton: some View {
        Button {
            Haptics.tick()
            focused.wrappedValue = false
            viewModel.attachFiles()
        } label: {
            Image.lucide(.plus).resizable().frame(width: 18, height: 18)
                .foregroundStyle(Color.r4(\.muted))
                .frame(width: 44, height: 44)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(viewModel.fileScope == nil)
        .accessibilityLabel("Attach")
        .accessibilityIdentifier("new-chat-attach")
    }

    private var projectChip: some View {
        Button(action: pickProject) {
            HStack(spacing: 8) {
                ProjectMarkView(projectId: viewModel.projectId, name: viewModel.project?.name)
                Text(viewModel.chipTitle).font(.r4(14, .medium)).lineLimit(1)
                Image.lucide(.chevronDown).resizable().frame(width: 12, height: 12)
            }
            .foregroundStyle(Color.r4(\.text))
            .padding(.horizontal, 12)
            .frame(minHeight: 44)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(!viewModel.ready)
        .accessibilityIdentifier("new-chat-project")
    }

    @ViewBuilder
    private var agentPill: some View {
        if viewModel.agents.count + viewModel.acpAgents.count > 1 {
            Menu {
                ForEach(viewModel.agents, id: \.agent) { option in
                    Button(option.agent.displayName) {
                        Haptics.tick()
                        viewModel.choose(agent: option.agent)
                    }
                }
                ForEach(viewModel.acpAgents, id: \.id) { option in
                    Button(option.label) {
                        Haptics.tick()
                        viewModel.choose(acp: option.id)
                    }
                }
            } label: {
                agentLabel
            }
            .accessibilityLabel("Agent")
            .accessibilityIdentifier("new-chat-agent")
        } else {
            agentLabel
        }
    }

    @ViewBuilder
    private var agentLabel: some View {
        if let agent = viewModel.agent {
            HStack(spacing: 6) {
                Image(agent.markAsset)
                    .renderingMode(agent.keepsOwnColor ? .original : .template)
                    .resizable()
                    .frame(width: 16, height: 16)
                Text(viewModel.agentTitle).font(.r4(14, .medium))
                if viewModel.agents.count + viewModel.acpAgents.count > 1 {
                    Image.lucide(.chevronDown).resizable().frame(width: 12, height: 12)
                }
            }
            .foregroundStyle(Color.r4(\.text))
            .frame(minHeight: 44)
        } else if viewModel.ready {
            Text("Waiting for agents…")
                .font(.r4(14))
                .foregroundStyle(Color.r4(\.muted))
                .frame(minHeight: 44)
                .accessibilityIdentifier("new-chat-waiting")
        }
    }

    private var sendButton: some View {
        Button {
            Task { await viewModel.create() }
        } label: {
            Group {
                if viewModel.starting {
                    ProgressView()
                } else {
                    Image.lucide(.arrowUp).resizable().frame(width: 18, height: 18)
                }
            }
            .foregroundStyle(Color.r4(\.ground))
            .frame(width: 36, height: 36)
            .background(Circle().fill(Color.r4(\.text)))
            .opacity(viewModel.canStart ? 1 : 0.35)
            .frame(width: 44, height: 44)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(!viewModel.canStart)
        .accessibilityLabel("Start chat")
        .accessibilityIdentifier("new-chat-start")
    }
}
