import XCTest
@testable import Markhor

final class ChatJumpRulesTests: XCTestCase {
    func testHiddenNearTheBottom() {
        XCTAssertFalse(ChatJumpRules.shows(distanceFromBottom: 0, visibleHeight: 600))
        XCTAssertFalse(ChatJumpRules.shows(distanceFromBottom: 200, visibleHeight: 600))
    }

    func testShownPastAThirdOfTheScreen() {
        XCTAssertTrue(ChatJumpRules.shows(distanceFromBottom: 201, visibleHeight: 600))
    }

    func testHiddenBeforeLayout() {
        XCTAssertFalse(ChatJumpRules.shows(distanceFromBottom: 500, visibleHeight: 0))
    }

    func testGlyphFollowsWork() {
        XCTAssertEqual(ChatJumpRules.glyph(working: true), .dots)
        XCTAssertEqual(ChatJumpRules.glyph(working: false), .arrow)
    }

    func testValueOnlyWhileWorking() {
        XCTAssertEqual(ChatJumpRules.accessibilityValue(working: true), "Agent is working")
        XCTAssertNil(ChatJumpRules.accessibilityValue(working: false))
    }

    func testModelTitleCarriesEffortWord() {
        XCTAssertEqual(ComposerLabels.modelTitle(model: "Sonnet 5.5", effort: "high"), "Sonnet 5.5 High")
        XCTAssertEqual(ComposerLabels.modelTitle(model: "Sonnet 5.5", effort: "default"), "Sonnet 5.5")
    }
}
