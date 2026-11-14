import SwiftUI

struct ChatArtifactsSheet: View {
    @ObservedObject var model: ChatArtifactsModel
    let actions: ChatArtifactActions
    let close: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(model.entries, id: \.path) { entry in
                        ChatArtifactRow(entry: entry, actions: actions)
                    }
                }
                .padding(.leading, 16)
                .padding(.trailing, 8)
            }
        }
        .background(Color.r4(\.ground).ignoresSafeArea())
    }

    private var header: some View {
        ZStack {
            Text("Artifacts")
                .font(.r4(17, .semibold))
                .foregroundStyle(Color.r4(\.text))
                .accessibilityAddTraits(.isHeader)
            HStack {
                Button(action: close) {
                    Image(systemName: "xmark")
                        .font(.system(size: 15, weight: .semibold))
                        .foregroundStyle(Color.r4(\.text))
                        .frame(width: 44, height: 44)
                        .background(Color.r4(\.raised), in: Circle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Close")
                Spacer()
            }
        }
        .padding(.horizontal, 12)
        .padding(.top, 14)
        .padding(.bottom, 4)
    }
}
