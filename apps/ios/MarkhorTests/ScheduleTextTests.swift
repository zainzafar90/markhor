import XCTest
@testable import Markhor

final class ScheduleTextTests: XCTestCase {
    private func row(enabled: Bool = true, next: String? = "2026-11-11T09:00:00Z", paused: String? = nil, last: String? = nil) -> ScheduleRow {
        ScheduleRow(taskId: "t1", name: "Nightly", enabled: enabled, version: 1, nextDueAt: next, pausedReason: paused, lastResult: last)
    }

    func testAnEnabledTaskNamesItsLocalNextRun() {
        let text = ScheduleText.next(row(), zone: TimeZone(identifier: "UTC")!, locale: Locale(identifier: "en_US"))

        XCTAssertTrue(text.hasPrefix("Next "))
        XCTAssertTrue(text.contains("9:00"))
    }

    func testOffAndPausedTasksSaySo() {
        XCTAssertEqual(ScheduleText.next(row(enabled: false)), "Off")
        XCTAssertEqual(ScheduleText.next(row(paused: "limit reached")), "Paused: limit reached")
    }

    func testLastResultReadsPlainly() {
        XCTAssertEqual(ScheduleText.last(row()), "Has not run yet")
        XCTAssertEqual(ScheduleText.last(row(last: "failed: offline")), "Last run failed: offline")
    }
}
