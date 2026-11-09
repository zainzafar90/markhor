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
}
