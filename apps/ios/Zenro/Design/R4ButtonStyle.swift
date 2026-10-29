import SwiftUI

/* primary is text on ground inverted; never accent */
struct R4ButtonStyle: ButtonStyle {
    enum Kind {
        case primary
        case secondary
    }

    let kind: Kind
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        let radius = R4Theme.radii.button

        configuration.label
            .font(.r4(16, .semibold))
            .foregroundStyle(foreground)
            .frame(maxWidth: .infinity, minHeight: 48)
            .background(background(pressed: configuration.isPressed))
            .clipShape(RoundedRectangle(cornerRadius: radius))
            .overlay(RoundedRectangle(cornerRadius: radius).stroke(border, lineWidth: 1))
    }

    private var foreground: Color {
        switch (kind, enabled) {
        case (.primary, true): .r4(\.ground)
        case (_, false): .r4(\.faint)
        case (.secondary, true): .r4(\.text)
        }
    }

    private var border: Color {
        kind == .primary && enabled ? .r4(\.text) : .r4(\.strongLine)
    }

    private func background(pressed: Bool) -> Color {
        switch (kind, enabled) {
        case (.primary, true): pressed ? .r4(\.muted) : .r4(\.text)
        case (_, false): .r4(\.raised)
        case (.secondary, true): pressed ? .r4(\.raised) : .r4(\.panel)
        }
    }
}

extension View {
    func r4Panel() -> some View {
        background(Color.r4(\.card))
            .clipShape(RoundedRectangle(cornerRadius: R4Theme.radii.panel))
            .overlay(RoundedRectangle(cornerRadius: R4Theme.radii.panel).stroke(Color.r4(\.line), lineWidth: 1))
    }
}
