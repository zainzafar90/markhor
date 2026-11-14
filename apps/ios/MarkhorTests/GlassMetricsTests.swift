import XCTest
@testable import Markhor

final class GlassMetricsTests: XCTestCase {
    func testPieceHeightIsFortyFourAtDefaultAndCapped() {
        XCTAssertEqual(GlassMetrics.pieceHeight(for: .large), 44)
        XCTAssertEqual(GlassMetrics.pieceHeight(for: .accessibilityExtraExtraExtraLarge), GlassMetrics.pieceLargest)
        XCTAssertGreaterThan(GlassMetrics.pieceHeight(for: .extraExtraLarge), 44)
    }

    func testHeaderHeightAddsTheGaps() {
        XCTAssertEqual(GlassMetrics.headerHeight(for: .large), 6 + 44 + 8)
    }

    func testTitleWidthFillsThenCaps() {
        XCTAssertEqual(GlassMetrics.titleWidth(available: 200), 200)
        XCTAssertEqual(GlassMetrics.titleWidth(available: 900), GlassMetrics.titleMax)
        XCTAssertEqual(GlassMetrics.titleWidth(available: GlassMetrics.titleMin), GlassMetrics.titleMin)
    }

    func testTitleWidthNeverExceedsWhatIsFree() {
        XCTAssertEqual(GlassMetrics.titleWidth(available: 80), 80)
        XCTAssertEqual(GlassMetrics.titleWidth(available: -10), 0)
    }

    func testReduceTransparencyDropsTheBlur() {
        XCTAssertTrue(GlassMetrics.usesBlur(reduceTransparency: false))
        XCTAssertFalse(GlassMetrics.usesBlur(reduceTransparency: true))
    }

    func testHighContrastMakesTheHairlineSolid() {
        XCTAssertEqual(GlassMetrics.lineAlpha(highContrast: true), 1)
        XCTAssertEqual(GlassMetrics.lineAlpha(highContrast: false), GlassMetrics.hairlineAlpha)
    }

    func testComposerButtonsMeetTheTapMinimumWithPadding() {
        XCTAssertGreaterThanOrEqual(GlassMetrics.composerButton + 2 * 4, TapArea.minimum)
    }
}
