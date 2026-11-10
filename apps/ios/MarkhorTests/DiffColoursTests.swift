import XCTest
@testable import Markhor

final class DiffColoursTests: XCTestCase {
    func testStandardKeepsThemeColours() {
        XCTAssertNil(DiffColours.standard.addHex)
        XCTAssertNil(DiffColours.standard.removeHex)
    }

    func testBlueOrangeSetsBothSides() {
        XCTAssertNotNil(DiffColours.blueOrange.addHex)
        XCTAssertNotEqual(DiffColours.blueOrange.addHex, DiffColours.blueOrange.removeHex)
    }

    func testUnknownSavedValueFallsBack() {
        UserDefaults.standard.set("nope", forKey: "markhor.diffColours")
        XCTAssertEqual(DiffColours.current, .standard)
        UserDefaults.standard.removeObject(forKey: "markhor.diffColours")
    }
}
