import XCTest
@testable import Markhor

final class ChatImageTests: XCTestCase {
    func testAWidePhotoIsShrunkToTheEdgeLimit() throws {
        let size = CGSize(width: 4800, height: 1200)
        let format = UIGraphicsImageRendererFormat.default()

        format.scale = 1

        let data = try XCTUnwrap(UIGraphicsImageRenderer(size: size, format: format).pngData { context in
            UIColor.red.setFill()
            context.fill(CGRect(origin: .zero, size: size))
        })
        let path = FileManager.default.temporaryDirectory.appendingPathComponent("image-test-\(UUID().uuidString).png")

        try data.write(to: path)
        defer { try? FileManager.default.removeItem(at: path) }

        let image = try XCTUnwrap(ChatImageDecode.image(atPath: path.path))

        XCTAssertEqual(max(image.size.width, image.size.height) * image.scale, CGFloat(ChatImageDecode.maxEdge))
    }

    func testAnUnreadableFileGivesNoImage() {
        XCTAssertNil(ChatImageDecode.image(atPath: "/nonexistent/image.png"))
    }

    @MainActor
    func testTheThumbnailCacheKeepsAndReturnsAnImage() {
        let cache = ChatThumbnailCache()
        let image = UIImage()

        cache.store(image, for: "one")

        XCTAssertNotNil(cache.image("one"))
        XCTAssertNil(cache.image("two"))
    }

    @MainActor
    func testTheCacheCostIsDecodedBytesAndWarningsEmptyIt() throws {
        let format = UIGraphicsImageRendererFormat.default()

        format.scale = 1

        let image = UIGraphicsImageRenderer(size: CGSize(width: 100, height: 50), format: format).image { context in
            UIColor.blue.setFill()
            context.fill(CGRect(x: 0, y: 0, width: 100, height: 50))
        }
        let cache = ChatThumbnailCache()

        XCTAssertGreaterThanOrEqual(ChatThumbnailCache.cost(of: image), 100 * 50 * 4)
        XCTAssertEqual(ChatThumbnailCache.costLimit, 64 * 1024 * 1024)

        cache.store(image, for: "one")
        NotificationCenter.default.post(name: UIApplication.didReceiveMemoryWarningNotification, object: nil)

        XCTAssertNil(cache.image("one"))
        XCTAssertTrue(cache.loadedKeys.isEmpty)
    }
}
