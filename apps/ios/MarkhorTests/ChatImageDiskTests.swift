import XCTest
@testable import Markhor

final class ChatImageDiskTests: XCTestCase {
    private var root: URL!

    override func setUpWithError() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("image-disk-\(UUID().uuidString)", isDirectory: true)
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: root)
    }

    private func key(_ id: String, env: String = "server-a", _ variant: ChatImageVariant = .thumbnail) throws -> ChatImageKey {
        try XCTUnwrap(ChatImageKey(environment: env, id: id, variant: variant))
    }

    private func bytes(_ count: Int) -> Data {
        Data(repeating: 7, count: count)
    }

    func testTheKeySeparatesEnvironmentIdAndVariant() throws {
        let base = try key("0195-aa")

        XCTAssertNotEqual(base.directory, try key("0195-aa", env: "server-b").directory)
        XCTAssertNotEqual(base.fileName, try key("0195-aa", .content).fileName)
        XCTAssertNotEqual(base.fileName, try key("0195-bb").fileName)
        XCTAssertEqual(base.directory, try key("other-id").directory)
        XCTAssertEqual(base.directory.count, 16)
    }

    func testAnIdThatCouldLeaveTheFolderIsRefused() {
        for id in ["", "../etc", "a/b", "a b", "a.png", String(repeating: "a", count: 65)] {
            XCTAssertNil(ChatImageKey(environment: "server-a", id: id, variant: .thumbnail), id)
        }

        XCTAssertNil(ChatImageKey(environment: "", id: "ok", variant: .thumbnail))
    }

    func testEvictionTakesTheLeastRecentlyUsedFirstAndStopsAtTheCap() {
        let now = Date()
        let entries = [
            ChatImageEntry(url: URL(fileURLWithPath: "/a"), size: 40, used: now.addingTimeInterval(-30)),
            ChatImageEntry(url: URL(fileURLWithPath: "/b"), size: 40, used: now.addingTimeInterval(-10)),
            ChatImageEntry(url: URL(fileURLWithPath: "/c"), size: 40, used: now.addingTimeInterval(-20)),
        ]

        XCTAssertEqual(ChatImageEviction.victims(entries, cap: 120), [])
        XCTAssertEqual(ChatImageEviction.victims(entries, cap: 100).map(\.url.path), ["/a"])
        XCTAssertEqual(ChatImageEviction.victims(entries, cap: 50).map(\.url.path), ["/a", "/c"])
        XCTAssertEqual(ChatImageEviction.victims(entries, cap: 0).map(\.url.path), ["/a", "/c", "/b"])
    }

    func testEqualAgesEvictByNameSoTheOrderIsStable() {
        let at = Date()
        let entries = ["/z", "/a", "/m"].map { ChatImageEntry(url: URL(fileURLWithPath: $0), size: 10, used: at) }

        XCTAssertEqual(ChatImageEviction.victims(entries, cap: 10).map(\.url.path), ["/a", "/m"])
    }

    func testAStoredImageIsReadBack() throws {
        let disk = ChatImageDisk(root: root, cap: 1_000)

        disk.store(bytes(10), key: try key("one"))

        XCTAssertEqual(disk.data(try key("one")), bytes(10))
        XCTAssertNil(disk.data(try key("two")))
        XCTAssertNil(disk.data(try key("one", env: "server-b")))
    }

    func testNewFilesAskForProtectionUntilFirstUnlock() {
        XCTAssertEqual(ChatImageDisk.fileProtection, .completeUntilFirstUserAuthentication)
    }

    private func filled(_ ids: [String]) throws -> ChatImageDisk {
        let disk = ChatImageDisk(root: root, cap: 1_000)

        for id in ids {
            disk.store(bytes(10), key: try key(id))
            Thread.sleep(forTimeInterval: 0.02)
        }

        return disk
    }

    func testTrimKeepsTheTotalUnderTheCapAndDropsTheOldestRead() throws {
        let disk = try filled(["a", "b", "c"])
        let small = ChatImageDisk(root: root, cap: 25)

        small.trim()

        XCTAssertNil(disk.data(try key("a")))
        XCTAssertNotNil(disk.data(try key("b")))
        XCTAssertNotNil(disk.data(try key("c")))
    }

    func testReadingAnImageSavesItFromEviction() throws {
        let disk = try filled(["a", "b", "c"])

        XCTAssertNotNil(disk.data(try key("a")))
        ChatImageDisk(root: root, cap: 25).trim()

        XCTAssertNotNil(disk.data(try key("a")))
        XCTAssertNil(disk.data(try key("b")))
    }

    func testAdoptingADownloadMovesItIntoTheCache() throws {
        let disk = ChatImageDisk(root: root, cap: 1_000)
        let source = FileManager.default.temporaryDirectory.appendingPathComponent("adopt-\(UUID().uuidString)")

        try bytes(12).write(to: source)

        let kept = try XCTUnwrap(disk.adopt(source, key: try key("big", .content)))

        XCTAssertFalse(FileManager.default.fileExists(atPath: source.path))
        XCTAssertEqual(try Data(contentsOf: kept), bytes(12))
    }

    func testRemovingAnEnvironmentLeavesTheOthers() throws {
        let disk = ChatImageDisk(root: root, cap: 1_000)

        disk.store(bytes(10), key: try key("one", env: "server-a"))
        disk.store(bytes(10), key: try key("one", env: "server-b"))
        disk.removeEnvironment("server-a")

        XCTAssertNil(disk.data(try key("one", env: "server-a")))
        XCTAssertNotNil(disk.data(try key("one", env: "server-b")))
    }

    func testClearingTheCacheEmptiesEveryServerAndReportsTheSize() throws {
        let disk = ChatImageDisk(root: root, cap: 1_000)

        disk.store(bytes(10), key: try key("one", env: "server-a"))
        disk.store(bytes(15), key: try key("one", env: "server-b"))

        XCTAssertEqual(disk.usedBytes(), 25)

        disk.clear()

        XCTAssertEqual(disk.usedBytes(), 0)
        XCTAssertNil(disk.data(try key("one", env: "server-b")))

        disk.store(bytes(5), key: try key("two"))

        XCTAssertEqual(disk.usedBytes(), 5)
    }
}
