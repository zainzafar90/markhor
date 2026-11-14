import SwiftUI

/* the whole snippet, scrolling both ways */
struct ChatCodeExpandedSheet: View {
    let code: String
    let language: String?
    let spans: [CodeSpan]
    let close: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            GeometryReader { area in
                ScrollView([.horizontal, .vertical]) {
                    Text(highlighted)
                        .fixedSize(horizontal: true, vertical: true)
                        .padding(16)
                        .textSelection(.enabled)
                        .frame(minWidth: area.size.width, minHeight: area.size.height, alignment: .topLeading)
                }
            }
        }
        .background(Color.r4(\.panel).ignoresSafeArea())
    }

    private var header: some View {
        ZStack {
            Text(language ?? "Code").font(.r4Mono(14)).foregroundStyle(Color.r4(\.muted))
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

    private var highlighted: AttributedString {
        let font = ChatCodeFont.current.font(14 * ChatTextSize.current.factor, style: .footnote)
        let styled = ChatCodeColour.attributed(code, spans: spans, font: font)

        return (try? AttributedString(styled, including: \.uiKit)) ?? AttributedString(code)
    }
}
