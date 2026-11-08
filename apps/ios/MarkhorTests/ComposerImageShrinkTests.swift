import XCTest
@testable import Markhor

final class ComposerImageShrinkTests: XCTestCase {
    func testSourceAboveFiftyMiBIsNotRead() {
        XCTAssertTrue(ComposerImageShrink.readable(bytes: 50 * 1024 * 1024))
        XCTAssertFalse(ComposerImageShrink.readable(bytes: 50 * 1024 * 1024 + 1))
    }
}
