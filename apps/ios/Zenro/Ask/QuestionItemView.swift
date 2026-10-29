/* Derived from Zeron (MIT, © 2026 Wing) */
import SwiftUI

struct QuestionItemView: View {
    let item: QuestionItem
    @ObservedObject var viewModel: QuestionViewModel

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if !item.header.isEmpty {
                Text(item.header.uppercased()).font(.r4(12, .semibold)).foregroundStyle(Color.r4(\.faint))
            }
            Text(item.question).font(.r4(17, .semibold)).foregroundStyle(Color.r4(\.text))
            if item.multiSelect {
                Text("Choose any that apply").font(.r4(13)).foregroundStyle(Color.r4(\.muted))
            }
            ForEach(item.options, id: \.label) { option in
                optionRow(option)
            }
            if item.allowOther {
                otherField
            }
        }
    }

    private func optionRow(_ option: QuestionChoice) -> some View {
        let selected = viewModel.picked[item.id]?.contains(option.label) == true

        return Button { viewModel.toggle(option.label, in: item) } label: {
            HStack(alignment: .top, spacing: 12) {
                marker(selected)
                VStack(alignment: .leading, spacing: 2) {
                    Text(option.label).font(.r4(15, .medium)).foregroundStyle(Color.r4(\.text))
                    if !option.description.isEmpty {
                        Text(option.description).font(.r4(13)).foregroundStyle(Color.r4(\.muted))
                    }
                }
                Spacer(minLength: 0)
            }
            .padding(12)
            .frame(maxWidth: .infinity, alignment: .leading)
            .r4Panel()
            .overlay(RoundedRectangle(cornerRadius: R4Theme.radii.panel).stroke(Color.r4(\.text), lineWidth: selected ? 1 : 0))
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }

    private func marker(_ selected: Bool) -> some View {
        ZStack {
            RoundedRectangle(cornerRadius: item.multiSelect ? 4 : 10)
                .stroke(Color.r4(selected ? \.text : \.strongLine), lineWidth: 1.5)
                .background(selected ? Color.r4(\.text) : .clear)
            if selected {
                Image.lucide(.check).resizable().padding(3).foregroundStyle(Color.r4(\.ground))
            }
        }
        .frame(width: 20, height: 20)
        .clipShape(RoundedRectangle(cornerRadius: item.multiSelect ? 4 : 10))
    }

    private var otherField: some View {
        TextField("Other", text: binding, axis: .vertical)
            .font(.r4(15))
            .textInputAutocapitalization(.sentences)
            .padding(12)
            .r4Panel()
            .accessibilityIdentifier("question-other")
    }

    private var binding: Binding<String> {
        Binding(
            get: { viewModel.other[item.id] ?? "" },
            set: {
                viewModel.other[item.id] = $0
                viewModel.typedOther(for: item)
            }
        )
    }
}
