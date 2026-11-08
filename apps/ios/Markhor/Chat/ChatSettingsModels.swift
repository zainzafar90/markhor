import SwiftUI

struct ChatSettingsModels: View {
    @ObservedObject var draft: ChatSettingsDraft

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            header.padding(.leading, 4)
            panel
            if let note = draft.models?.problem {
                Text(note).font(.r4(13)).foregroundStyle(Color.r4(\.needsYou))
            }
            if draft.showsSearch {
                search
            }
        }
    }

    @ViewBuilder
    private var header: some View {
        if draft.showsAgents {
            Text("Model").font(.r4(15, .medium)).foregroundStyle(Color.r4(\.muted))
        } else {
            HStack(spacing: 8) {
                AgentMark(agent: draft.initial.agent, size: 18, tint: draft.initial.agent.keepsOwnColor ? Color.r4(\.accent) : Color.r4(\.muted))
                Text(draft.initial.agent.displayName).font(.r4(15, .medium)).foregroundStyle(Color.r4(\.muted))
            }
        }
    }

    @ViewBuilder
    private var panel: some View {
        if let note = draft.modelsNote {
            Text(note)
                .font(.r4(15))
                .foregroundStyle(Color.r4(\.muted))
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(14)
                .r4Panel()
        } else if draft.models == nil {
            ProgressView().frame(maxWidth: .infinity, minHeight: 80).r4Panel()
        } else {
            ForEach(ModelProviderGroups.groups(draft.visibleModels), id: \.title) { group in
                section(group)
            }
        }
    }

    private func section(_ group: ModelGroup) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            if let title = group.title {
                Text(title).font(.r4(13, .medium)).foregroundStyle(Color.r4(\.muted)).padding(.leading, 4)
            }

            VStack(spacing: 0) {
                ForEach(group.models, id: \.id) { option in
                    row(option)
                    if option.id != group.models.last?.id {
                        RowDivider()
                    }
                }
            }
            .r4Panel()
        }
    }

    private func row(_ option: ModelOption) -> some View {
        Button {
            Haptics.tick()
            draft.pick(model: option)
        } label: {
            HStack(spacing: 10) {
                Text(option.label).font(.r4(16)).foregroundStyle(Color.r4(\.text))
                if option.isDefault, option.label != "Agent default" {
                    Text("Default")
                        .font(.r4(12, .medium))
                        .foregroundStyle(Color.r4(\.muted))
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .background(Color.r4(\.raised), in: RoundedRectangle(cornerRadius: 6))
                }
                Spacer()
                if draft.isSelected(option) {
                    Image.lucide(.check).resizable().frame(width: 16, height: 16).foregroundStyle(Color.r4(\.text))
                }
            }
            .padding(.horizontal, 14)
            .frame(minHeight: 52)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(draft.isSelected(option) ? .isSelected : [])
    }

    private var search: some View {
        TextField("Find a model", text: $draft.query)
            .font(.r4(16))
            .padding(.horizontal, 14)
            .frame(minHeight: 48)
            .background(Color.r4(\.card), in: Capsule())
            .overlay(Capsule().stroke(Color.r4(\.line), lineWidth: 1))
            .autocorrectionDisabled()
    }
}
