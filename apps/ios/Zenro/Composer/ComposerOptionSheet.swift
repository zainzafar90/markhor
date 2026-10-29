import SwiftUI

struct ComposerOption: Identifiable, Equatable {
    let id: String
    let title: String
    var detail: String = ""
    var selected = false
}

@MainActor
final class ComposerOptionModel: ObservableObject {
    @Published var options: [ComposerOption] = []
    @Published var loading = true
    @Published var problem: String?
    @Published var saving: String?

    func fill(_ options: [ComposerOption], problem: String? = nil) {
        self.options = options
        self.problem = problem
        loading = false
    }
}

struct ComposerOptionSheet: View {
    let title: String
    @ObservedObject var state: ComposerOptionModel
    let pick: (String) -> Void
    let close: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                Text(title).font(.r4(22, .semibold)).foregroundStyle(Color.r4(\.text))
                Spacer()
                Button("Done", action: close).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
            }
            .padding(.top, 12)
            if let problem = state.problem {
                Text(problem).font(.r4(13)).foregroundStyle(Color.r4(\.needsYou))
            }
            content
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 16)
        .background(Color.r4(\.ground).ignoresSafeArea())
    }

    @ViewBuilder
    private var content: some View {
        if state.loading {
            ProgressView().frame(maxWidth: .infinity).padding(.top, 24)
        } else if state.options.isEmpty {
            Text("Nothing to choose here.").font(.r4(15)).foregroundStyle(Color.r4(\.faint))
        } else {
            ScrollView {
                VStack(spacing: 0) {
                    ForEach(state.options) { option in
                        row(option)
                        if option.id != state.options.last?.id {
                            RowDivider()
                        }
                    }
                }
                .r4Panel()
            }
        }
    }

    private func row(_ option: ComposerOption) -> some View {
        Button { pick(option.id) } label: {
            HStack(spacing: 12) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(option.title).font(.r4(16, .medium)).foregroundStyle(Color.r4(\.text))
                    if !option.detail.isEmpty {
                        Text(option.detail).font(.r4(13)).foregroundStyle(Color.r4(\.muted)).multilineTextAlignment(.leading)
                    }
                }
                Spacer()
                if state.saving == option.id {
                    ProgressView()
                } else if option.selected {
                    Image.lucide(.check).resizable().frame(width: 16, height: 16).foregroundStyle(Color.r4(\.text))
                }
            }
            .padding(14)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(option.selected ? .isSelected : [])
    }
}
