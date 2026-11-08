import XCTest
@testable import Markhor

final class ProjectInitialTests: XCTestCase {
    func testTheFirstLetterIsUppercased() {
        XCTAssertEqual(ProjectInitial.of("markhor"), "M")
        XCTAssertEqual(ProjectInitial.of("  zeron"), "Z")
    }

    func testNoNameShowsADot() {
        XCTAssertEqual(ProjectInitial.of(nil), "\u{00B7}")
        XCTAssertEqual(ProjectInitial.of("  "), "\u{00B7}")
    }
}
