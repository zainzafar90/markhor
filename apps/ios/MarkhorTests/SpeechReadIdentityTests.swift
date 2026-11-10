import XCTest
@testable import Markhor

final class SpeechReadIdentityTests: XCTestCase {
    func testOnlyTheCurrentReadIsCurrent() {
        let older = NSObject()
        let newer = NSObject()

        XCTAssertTrue(SpeechReadIdentity.isCurrent(ObjectIdentifier(newer), ObjectIdentifier(newer)))
        XCTAssertFalse(SpeechReadIdentity.isCurrent(ObjectIdentifier(older), ObjectIdentifier(newer)))
        XCTAssertFalse(SpeechReadIdentity.isCurrent(ObjectIdentifier(older), nil))
    }
}
