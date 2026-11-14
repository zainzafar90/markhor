import CoreGraphics

enum ChatJumpGlyph: Equatable {
    case dots
    case arrow
}

enum ChatJumpRules {
    static func shows(distanceFromBottom: CGFloat, visibleHeight: CGFloat) -> Bool {
        visibleHeight > 0 && distanceFromBottom > visibleHeight / 3
    }

    static func glyph(working: Bool) -> ChatJumpGlyph {
        working ? .dots : .arrow
    }

    static func accessibilityValue(working: Bool) -> String? {
        working ? "Agent is working" : nil
    }
}
