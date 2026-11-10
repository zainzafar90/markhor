import SwiftUI

struct ChatSettingsOptions: View {
    @ObservedObject var draft: ChatSettingsDraft

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Options").font(.r4(15, .medium)).foregroundStyle(Color.r4(\.muted)).padding(.leading, 4)
            VStack(spacing: 0) {
                reasoning
                RowDivider()
                permission
                RowDivider()
                toggle("Plan", isOn: $draft.plan)
                ForEach(draft.toggles, id: \.field) { option in
                    RowDivider()
                    toggle(option.label, isOn: Binding(get: { option.on }, set: { _ in draft.flip(option) }))
                }
            }
            .r4Panel()
            .disabled(draft.isSwitching)
            .opacity(draft.isSwitching ? 0.5 : 1)
        }
    }

    private func toggle(_ title: String, isOn: Binding<Bool>) -> some View {
        Toggle(title, isOn: isOn)
            .font(.r4(16))
            .tint(Color.r4(\.text))
            .foregroundStyle(Color.r4(\.text))
            .padding(.horizontal, 14)
            .frame(minHeight: 52)
    }

    private var reasoning: some View {
        menu("Reasoning", value: draft.effortLabel, disabled: draft.efforts.isEmpty) {
            ForEach(draft.efforts, id: \.self) { effort in
                Button { draft.effort = effort } label: { check(effort.capitalized, on: effort == draft.effort) }
            }
        }
    }

    private var permission: some View {
        menu("Permission", value: draft.permissionLabel, disabled: false) {
            ForEach(draft.initial.permissionOptions, id: \.kind) { option in
                Button { draft.permission = option.kind } label: { check(option.label, on: option.kind == draft.permission) }
            }
        }
    }

    private func menu<Items: View>(_ title: String, value: String, disabled: Bool, @ViewBuilder _ items: () -> Items) -> some View {
        Menu(content: items) {
            HStack(spacing: 6) {
                Text(title).font(.r4(16)).foregroundStyle(Color.r4(\.text))
                Spacer()
                Text(value).font(.r4(16)).foregroundStyle(Color.r4(\.muted))
                Image.lucide(.chevronRight).resizable().frame(width: 12, height: 12).foregroundStyle(Color.r4(\.faint))
            }
            .padding(.horizontal, 14)
            .frame(minHeight: 52)
            .contentShape(Rectangle())
        }
        .disabled(disabled)
        .opacity(disabled ? 0.5 : 1)
    }

    @ViewBuilder
    private func check(_ title: String, on: Bool) -> some View {
        if on {
            Label(title, systemImage: "checkmark")
        } else {
            Text(title)
        }
    }
}
