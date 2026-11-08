import XCTest
@testable import Markhor

final class ComposerRestoreTests: XCTestCase {
    func testAFailedSendReturnsAheadOfNewerTyping() {
        XCTAssertEqual(restoredText(current: "", sent: "hello"), "hello")
        XCTAssertEqual(restoredText(current: "next", sent: "hello"), "hello\nnext")
    }
}
