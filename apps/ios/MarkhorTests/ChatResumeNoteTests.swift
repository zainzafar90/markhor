import XCTest
@testable import Markhor

final class ChatResumeNoteTests: XCTestCase {
    private func state(_ armed: ResumeArmed?) -> ResumeState {
        ResumeState(autoResume: true, offered: true, resetsAt: nil, armed: armed)
    }

    func testNothingWaitingGivesNoNote() {
        XCTAssertNil(ChatResumeNote.text(nil))
        XCTAssertNil(ChatResumeNote.text(state(nil)))
    }

    func testAWaitingResumeNamesItsLocalTime() {
        let note = ChatResumeNote.text(
            state(ResumeArmed(taskId: "t1", resumesAt: "2026-11-11T10:01:00Z")),
            zone: TimeZone(identifier: "UTC")!, locale: Locale(identifier: "en_US")
        )

        XCTAssertTrue(note?.hasPrefix("Resumes at ") == true)
        XCTAssertTrue(note?.contains("10:01") == true)
    }

    func testAnUnreadableTimeStillSaysAResumeWaits() {
        XCTAssertEqual(ChatResumeNote.text(state(ResumeArmed(taskId: "t1", resumesAt: "soon"))), "Resume is waiting")
    }

    func testOnlyAWaitingResumeCanBeCancelled() {
        XCTAssertNil(ChatResumeNote.cancelableTask(state(nil)))
        XCTAssertEqual(ChatResumeNote.cancelableTask(state(ResumeArmed(taskId: "t1", resumesAt: "x"))), "t1")
    }
}
