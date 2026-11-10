import XCTest
@testable import Markhor

final class ScheduleMergeTests: XCTestCase {
    private func row(_ id: String, _ enabled: Bool, _ version: UInt64) -> ScheduleRow {
        ScheduleRow(taskId: id, name: id, enabled: enabled, version: version, nextDueAt: nil, pausedReason: nil, lastResult: nil)
    }

    func testStaleReadNeverReplacesNewerRow() {
        let merged = ScheduleMerge.rows(current: [row("a", false, 2)], incoming: [row("a", true, 1)])

        XCTAssertEqual(merged.map(\.enabled), [false])
    }

    func testNewerAndNewRowsAreTaken() {
        let merged = ScheduleMerge.rows(current: [row("a", true, 1)], incoming: [row("a", false, 2), row("b", true, 1)])

        XCTAssertEqual(merged.map(\.version), [2, 1])
        XCTAssertEqual(merged.map(\.taskId), ["a", "b"])
    }
}
