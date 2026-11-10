import XCTest
@testable import Markhor

final class ChatTextSizeTests: XCTestCase {
    func testStandardKeepsTheSystemSize() {
        XCTAssertEqual(ChatTextSize.standard.factor, 1)
    }

    func testChoicesGrowInOrder() {
        let factors = ChatTextSize.allCases.map(\.factor)

        XCTAssertEqual(factors, factors.sorted())
    }

    func testPinnedThemesKeepOnePaletteAndStyle() {
        XCTAssertEqual(ThemeChoice.dracula.palette.light.ground, R4.dracula.ground)
        XCTAssertEqual(ThemeChoice.system.palette.light.ground, R4.paper.ground)
        XCTAssertEqual(ThemeChoice.latte.style, .light)
        XCTAssertEqual(ThemeChoice.dracula.style, .dark)
        XCTAssertEqual(ThemeChoice.system.style, .unspecified)
    }
}
