import XCTest
@testable import Markhor

final class ChatViewTempSweepTests: XCTestCase {
    func testRemovesOnlyViewCopiesOlderThanAnHour() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("sweep-\(UUID().uuidString)")
        let now = Date()

        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        for (name, age) in [("view-old", 7200.0), ("view-new", 60.0), ("other-old", 7200.0)] {
            let file = dir.appendingPathComponent(name)

            try Data("x".utf8).write(to: file)
            try FileManager.default.setAttributes([.modificationDate: now.addingTimeInterval(-age)], ofItemAtPath: file.path)
        }

        ChatViewTempSweep.run(in: dir, now: now)

        XCTAssertEqual(try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted(), ["other-old", "view-new"])
    }
}
