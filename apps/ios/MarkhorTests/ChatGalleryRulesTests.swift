import XCTest
@testable import Markhor

final class ChatGalleryRulesTests: XCTestCase {
    private let phone = CGSize(width: 393, height: 852)

    func testThePositionReadsOneBased() {
        XCTAssertEqual(ChatGalleryCount.text(index: 2, count: 12), "3 / 12")
        XCTAssertEqual(ChatGalleryCount.label(name: "a.png", index: 2, count: 12), "a.png, image 3 of 12")
        XCTAssertEqual(ChatGalleryCount.label(name: "a.png", index: 0, count: 1), "a.png")
        XCTAssertEqual(ChatGalleryCount.announcement(index: 0, count: 7), "image 1 of 7")
    }

    func testSteppingStopsAtTheEnds() {
        XCTAssertEqual(ChatGalleryCount.stepped(0, by: -1, count: 5), 0)
        XCTAssertEqual(ChatGalleryCount.stepped(4, by: 1, count: 5), 4)
        XCTAssertEqual(ChatGalleryCount.stepped(2, by: 1, count: 5), 3)
    }

    func testFullPicturesStayOnlyForThePageAndItsNeighbours() {
        XCTAssertTrue(ChatGalleryCount.keepsFull(3, current: 4))
        XCTAssertTrue(ChatGalleryCount.keepsFull(4, current: 4))
        XCTAssertFalse(ChatGalleryCount.keepsFull(2, current: 4))
        XCTAssertFalse(ChatGalleryCount.keepsFull(6, current: 4))
    }

    func testAPictureFitsInsideTheBoxAndKeepsItsShape() {
        let wide = ChatGalleryFit.fitted(CGSize(width: 800, height: 400), in: phone)
        let tall = ChatGalleryFit.fitted(CGSize(width: 100, height: 4000), in: phone)

        XCTAssertEqual(wide.width, 393, accuracy: 0.01)
        XCTAssertEqual(wide.height, 196.5, accuracy: 0.01)
        XCTAssertEqual(tall.height, 852, accuracy: 0.01)
        XCTAssertEqual(ChatGalleryFit.fitted(.zero, in: phone), .zero)
    }

    func testOnlyAPictureShownUnderHalfSizeIsLong() {
        XCTAssertTrue(ChatGalleryFit.isLong(natural: CGSize(width: 390, height: 3600), in: phone))
        XCTAssertFalse(ChatGalleryFit.isLong(natural: CGSize(width: 390, height: 800), in: phone))
        XCTAssertFalse(ChatGalleryFit.isLong(natural: .zero, in: phone))
    }

    func testActualWidthFillsTheBoxWidth() {
        let fitted = ChatGalleryFit.fitted(CGSize(width: 390, height: 3600), in: phone)
        let zoom = ChatGalleryFit.actualWidthZoom(fitted: fitted, in: phone)

        XCTAssertEqual(fitted.width * zoom, phone.width, accuracy: 0.01)
        XCTAssertEqual(ChatGalleryFit.actualWidthZoom(fitted: .zero, in: phone), 1)
    }

    func testDoubleTapTogglesFitAndTheNextZoom() {
        XCTAssertEqual(ChatGalleryFit.nextZoom(current: 1, long: false, actualWidth: 3), ChatGalleryFit.tapZoom)
        XCTAssertEqual(ChatGalleryFit.nextZoom(current: 1, long: true, actualWidth: 3), 3)
        XCTAssertEqual(ChatGalleryFit.nextZoom(current: 1, long: true, actualWidth: 1), ChatGalleryFit.tapZoom)
        XCTAssertEqual(ChatGalleryFit.nextZoom(current: 2, long: false, actualWidth: 3), 1)
        XCTAssertEqual(ChatGalleryFit.nextZoom(current: 3, long: true, actualWidth: 3), 1)
    }

    func testOnlyFitScaleAllowsPaging() {
        XCTAssertTrue(ChatGalleryFit.isAtFit(1))
        XCTAssertFalse(ChatGalleryFit.isAtFit(1.5))
    }

    func testTheZoomRectStaysInsideThePicture() {
        let content = CGSize(width: 100, height: 800)
        let top = ChatGalleryFit.zoomRect(scale: 4, centre: CGPoint(x: 50, y: 5), box: phone, content: content)
        let end = ChatGalleryFit.zoomRect(scale: 4, centre: CGPoint(x: 50, y: 790), box: phone, content: content)

        XCTAssertEqual(top.minY, 0)
        XCTAssertEqual(end.maxY, 800, accuracy: 0.01)
        XCTAssertEqual(top.width, phone.width / 4, accuracy: 0.01)
    }

    func testATallShotKeepsItsWidthWhenDecoded() {
        XCTAssertEqual(ChatImageDecode.edgeLimit(natural: CGSize(width: 1170, height: 10000)), 10000)
        XCTAssertEqual(ChatImageDecode.edgeLimit(natural: CGSize(width: 4000, height: 3000)), ChatImageDecode.maxEdge)
        XCTAssertEqual(ChatImageDecode.edgeLimit(natural: CGSize(width: 600, height: 800)), 800)
        XCTAssertEqual(ChatImageDecode.edgeLimit(natural: .zero), ChatImageDecode.maxEdge)
    }

    @MainActor
    func testTheCacheListsOnlyWhatItStillHolds() {
        let cache = ChatThumbnailCache()

        cache.store(UIImage(), for: galleryAttachmentKey(id: "a"))
        cache.store(UIImage(), for: galleryProjectKey(path: "p.png"))

        XCTAssertEqual(Set(cache.loadedKeys), ["att:a", "path:p.png"])
    }

    func testAnImageOutsideTheChatOpensAlone() {
        let item = galleryAttachmentItem(id: "staged", name: "shot.png")
        let opening = galleryOpening(items: [], open: item)

        XCTAssertEqual(opening.items.map(\.key), ["att:staged"])
        XCTAssertEqual(opening.start, 0)
    }
}
