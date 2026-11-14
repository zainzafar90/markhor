import XCTest
@testable import Markhor

@MainActor
final class HeaderGlyphTests: XCTestCase {
    func testEveryHeaderSymbolExists() {
        for name in ["arrow.left", "folder", "arrow.triangle.branch", "plus", "slider.horizontal.3"] {
            XCTAssertNotNil(HeaderGlyph.image(name), name)
        }
    }

    func testButtonsMeetTheHitMinimumAndAreLabelled() {
        let button = HeaderGlyph.button("folder", label: "Files")

        XCTAssertEqual(HeaderGlyph.hit, TapArea.minimum)
        XCTAssertEqual(button.accessibilityLabel, "Files")
        XCTAssertEqual(button.constraints.map(\.constant).sorted(), [44, 44])
    }

    func testGlyphSizeIsInTheAgreedRange() {
        XCTAssertTrue((17...18).contains(HeaderGlyph.pointSize))
    }
}
