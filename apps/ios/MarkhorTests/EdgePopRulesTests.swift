import XCTest
@testable import Markhor

final class EdgePopRulesTests: XCTestCase {
    func testRootScreenDoesNotPop() {
        XCTAssertFalse(EdgePopNavigationController.canPop(depth: 1, transitioning: false))
    }

    func testPushedScreenPops() {
        XCTAssertTrue(EdgePopNavigationController.canPop(depth: 2, transitioning: false))
    }

    func testNoPopWhileTransitioning() {
        XCTAssertFalse(EdgePopNavigationController.canPop(depth: 2, transitioning: true))
    }
}
