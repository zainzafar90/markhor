import SwiftUI

/* the composer's surface: panel, hairline, composer radius */
struct NewChatField: View {
    @Binding var text: String
    var focused: FocusState<Bool>.Binding

    var body: some View {
        ZStack(alignment: .topLeading) {
            if text.isEmpty {
                Text("Message").font(.r4(16)).foregroundStyle(Color.r4(\.faint)).padding(.horizontal, 6).padding(.vertical, 8)
            }
            TextEditor(text: $text)
                .font(.r4(16))
                .foregroundStyle(Color.r4(\.text))
                .tint(Color.r4(\.text))
                .scrollContentBackground(.hidden)
                .autocorrectionDisabled()
                .textInputAutocapitalization(.never)
                .focused(focused)
                .accessibilityIdentifier("new-chat-text")
        }
        .frame(minHeight: 110, maxHeight: 180)
        .padding(10)
        .background(Color.r4(\.panel))
        .clipShape(RoundedRectangle(cornerRadius: R4Theme.radii.composer))
        .overlay(RoundedRectangle(cornerRadius: R4Theme.radii.composer).stroke(Color.r4(\.line), lineWidth: 1))
    }
}
