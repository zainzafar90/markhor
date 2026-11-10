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

final class DiffContrastTests: XCTestCase {
    private let lightGrounds: [UInt32] = [R4.paper, R4.latte, R4.tokyoDay, R4.githubLight].map(\.ground)

    func testLightVariantsReadOnEveryLightTheme() throws {
        let mode = DiffColours.blueOrange

        for ground in lightGrounds {
            XCTAssertGreaterThanOrEqual(DiffContrast.tintContrast(text: try XCTUnwrap(mode.addLightHex), ground: ground), 4.5)
            XCTAssertGreaterThanOrEqual(DiffContrast.tintContrast(text: try XCTUnwrap(mode.removeLightHex), ground: ground), 4.5)
        }
    }

    func testOldValuesFailOnPaper() {
        XCTAssertLessThan(DiffContrast.tintContrast(text: 0x4C8DFF, ground: R4.paper.ground), 4.5)
    }

    func testGroundsSplitLightFromDark() {
        XCTAssertTrue(lightGrounds.allSatisfy(DiffContrast.isLight))
        XCTAssertFalse(DiffContrast.isLight(R4.night.ground))
        XCTAssertFalse(DiffContrast.isLight(R4.githubDark.ground))
    }
}
