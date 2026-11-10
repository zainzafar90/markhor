import SwiftUI

struct FileFindBar: View {
    @Binding var query: String
    let count: Int
    let active: Int
    let onNext: () -> Void
    let onPrevious: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            TextField("Find in file", text: $query)
                .font(.r4(16)).foregroundStyle(Color.r4(\.text))
                .textInputAutocapitalization(.never).autocorrectionDisabled()
                .submitLabel(.search).onSubmit(onNext)
                .padding(.horizontal, 12).frame(height: 40)
                .overlay(RoundedRectangle(cornerRadius: 10).stroke(Color.r4(\.strongLine), lineWidth: 1))
            Text(FileFind.countText(query: query, count: count, active: active))
                .font(.r4(13)).foregroundStyle(Color.r4(\.muted)).lineLimit(1)
            step("Previous match", flip: true, action: onPrevious)
            step("Next match", flip: false, action: onNext)
        }
        .padding(.horizontal, 16).padding(.vertical, 8)
    }

    private func step(_ label: String, flip: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image.lucide(.chevronDown).resizable().frame(width: 18, height: 18)
                .rotationEffect(.degrees(flip ? 180 : 0))
                .foregroundStyle(Color.r4(\.text)).r4TapArea()
        }
        .accessibilityLabel(label)
    }
}
