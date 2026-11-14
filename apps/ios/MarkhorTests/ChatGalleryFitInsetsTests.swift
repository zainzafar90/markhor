import XCTest
@testable import Markhor

@MainActor
final class ChatGalleryFitInsetsTests: XCTestCase {
    private let portrait = CGSize(width: 393, height: 852)
    private let island = UIEdgeInsets(top: 59, left: 0, bottom: 34, right: 0)

    func testTheFitBoxClearsTheStatusBarTopBarAndPill() {
        let insets = ChatGalleryChrome.fitInsets(safe: island)
        let box = ChatGalleryFit.fitBox(bounds: portrait, insets: insets)

        XCTAssertEqual(insets.top, 59 + ChatGalleryChrome.top)
        XCTAssertEqual(insets.bottom, 34 + ChatGalleryChrome.bottom)
        XCTAssertEqual(box.width, 393)
        XCTAssertEqual(box.height, 852 - insets.top - insets.bottom)
    }

    func testATallPictureAtFitStaysBelowTheTopBar() {
        let insets = ChatGalleryChrome.fitInsets(safe: island)
        let box = ChatGalleryFit.fitBox(bounds: portrait, insets: insets)
        let fitted = ChatGalleryFit.fitted(CGSize(width: 100, height: 4000), in: box)
        let inset = ChatGalleryFit.contentInset(content: fitted, bounds: portrait, insets: insets)

        XCTAssertEqual(fitted.height, box.height, accuracy: 0.001)
        XCTAssertEqual(inset.top, insets.top, accuracy: 0.001)
        XCTAssertEqual(inset.bottom, insets.bottom, accuracy: 0.001)
    }

    func testAShortPictureCentresInsideTheFitBox() {
        let insets = ChatGalleryChrome.fitInsets(safe: island)
        let inset = ChatGalleryFit.contentInset(content: CGSize(width: 393, height: 200), bounds: portrait, insets: insets)
        let box = ChatGalleryFit.fitBox(bounds: portrait, insets: insets)

        XCTAssertEqual(inset.top, insets.top + (box.height - 200) / 2, accuracy: 0.001)
        XCTAssertEqual(inset.top - insets.top, inset.bottom - insets.bottom, accuracy: 0.001)
    }

    func testAZoomedPictureMayScrollBeyondTheBoxButRestsInsideIt() {
        let insets = ChatGalleryChrome.fitInsets(safe: island)
        let inset = ChatGalleryFit.contentInset(content: CGSize(width: 800, height: 3000), bounds: portrait, insets: insets)

        XCTAssertEqual(inset, insets)
    }

    func testLandscapeKeepsTheSideSafeAreaAndTheBars() {
        let landscape = CGSize(width: 852, height: 393)
        let safe = UIEdgeInsets(top: 0, left: 59, bottom: 21, right: 59)
        let box = ChatGalleryFit.fitBox(bounds: landscape, insets: ChatGalleryChrome.fitInsets(safe: safe))

        XCTAssertEqual(box.width, 852 - 118)
        XCTAssertEqual(box.height, 393 - 21 - ChatGalleryChrome.top - ChatGalleryChrome.bottom)
        XCTAssertGreaterThan(box.height, 0)
    }

    func testATinyBoundsNeverGoesNegative() {
        XCTAssertEqual(ChatGalleryFit.fitBox(bounds: CGSize(width: 40, height: 40), insets: ChatGalleryChrome.fitInsets(safe: island)), CGSize(width: 40, height: 0))
    }
}
