import SwiftUI

struct NewChatModelMenu: View {
    @ObservedObject var choices: NewChatChoicesModel

    var body: some View {
        if NewChatChoiceRules.offersModels(choices.models) {
            Menu {
                if choices.offersDefaultModel {
                    Button {
                        Haptics.tick()
                        choices.pickDefaultModel()
                    } label: {
                        if choices.isDefaultModel {
                            Label("Default", systemImage: "checkmark")
                        } else {
                            Text("Default")
                        }
                    }
                }
                ForEach(choices.models, id: \.id) { option in
                    Button {
                        Haptics.tick()
                        choices.pick(model: option)
                    } label: {
                        if choices.isPicked(model: option) {
                            Label(option.label, systemImage: "checkmark")
                        } else {
                            Text(option.label)
                        }
                    }
                }
            } label: {
                HStack(spacing: 6) {
                    Text(choices.modelTitle).font(.r4(14, .medium)).lineLimit(1)
                    Image.lucide(.chevronDown).resizable().frame(width: 12, height: 12)
                }
                .foregroundStyle(Color.r4(\.text))
                .frame(minHeight: 44)
            }
            .accessibilityLabel("Model")
            .accessibilityValue(choices.modelTitle)
            .accessibilityIdentifier("new-chat-model")
        }
    }
}
