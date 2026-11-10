import XCTest
@testable import Markhor

final class ComposerDictationGateTests: XCTestCase {
    func testASecondStartIsRefusedWhileOneIsPending() {
        var gate = ComposerDictationGate()

        XCTAssertNotNil(gate.begin())
        XCTAssertNil(gate.begin())
    }

    func testCancelMakesThePendingCallbackStale() {
        var gate = ComposerDictationGate()
        let token = gate.begin()!

        XCTAssertTrue(gate.accepts(token))
        gate.cancel()
        XCTAssertFalse(gate.accepts(token))
    }

    func testAnOldTokenNeverMatchesANewStart() {
        var gate = ComposerDictationGate()
        let old = gate.begin()!

        gate.cancel()

        let fresh = gate.begin()!

        XCTAssertFalse(gate.accepts(old))
        XCTAssertTrue(gate.accepts(fresh))
    }

    func testFinishAllowsTheNextStart() {
        var gate = ComposerDictationGate()

        _ = gate.begin()
        gate.finish()
        XCTAssertNotNil(gate.begin())
    }
}
