import XCTest
@testable import Markhor

@MainActor
final class HeaderGlyphTests: XCTestCase {
    private let names = ["arrow.left", "folder", "arrow.triangle.branch", "plus", "slider.horizontal.3"]

    func testEveryHeaderSymbolExists() {
        for name in names {
            XCTAssertNotNil(HeaderGlyph.image(name), name)
        }
    }

    func testButtonsMeetTheHitMinimumAndAreLabelled() {
        let button = HeaderGlyph.button("folder", label: "Files")

        XCTAssertEqual(HeaderGlyph.hit, TapArea.minimum)
        XCTAssertEqual(button.accessibilityLabel, "Files")
        XCTAssertEqual(button.constraints.map(\.constant).sorted(), [36, 44])
    }

    func testGlyphConfigurationIsSharedAtFifteenRegular() {
        XCTAssertEqual(HeaderMetrics.glyphPoints, 15)
        XCTAssertEqual(HeaderMetrics.weight, UIImage.SymbolWeight.regular)

        for name in names {
            let factor = HeaderGlyph.factor(name)
            let shared = UIImage(systemName: name, withConfiguration: HeaderMetrics.configuration)

            XCTAssertTrue((0.85...1.15).contains(factor), name)
            XCTAssertEqual(HeaderGlyph.image(name)?.size == shared?.size, factor == 1, name)
        }
    }

    func testRenderedGlyphHeightsMatchWithinOnePoint() throws {
        let heights = try names.map { try inkHeight(of: HeaderGlyph.image($0)) }

        print("HEADER-GLYPH-HEIGHTS", zip(names, heights).map { "\($0)=\($1)" })
        XCTAssertLessThanOrEqual((heights.max() ?? 0) - (heights.min() ?? 0), 1)
    }

    func testPillInsetsAreSymmetric() {
        for count in 2...3 {
            let insets = HeaderMetrics.pillInsets(actions: count)

            XCTAssertEqual(insets.leading, insets.trailing)
            XCTAssertEqual(
                insets.leading + CGFloat(count - 1) * HeaderMetrics.centreSpacing + insets.trailing,
                HeaderMetrics.pillWidth(actions: count)
            )
        }
    }

    func testPillMetricsAgreeWithTheHitRule() {
        XCTAssertEqual(HeaderMetrics.pillHeight, 32)
        XCTAssertEqual(HeaderMetrics.centreSpacing, 36)
        XCTAssertGreaterThanOrEqual(HeaderMetrics.hitWidth, 36)
        XCTAssertEqual(HeaderMetrics.hitHeight, TapArea.minimum)
    }

    func testMarkNeverExceedsEleven() {
        XCTAssertEqual(HeaderMetrics.markSize(for: .large), 9)
        XCTAssertEqual(HeaderMetrics.markSize(for: .accessibilityExtraExtraExtraLarge), 11)
    }

    private func inkHeight(of image: UIImage?) throws -> CGFloat {
        let image = try XCTUnwrap(image)
        let format = UIGraphicsImageRendererFormat()

        format.scale = 3

        let size = CGSize(width: 40, height: 40)
        let drawn = UIGraphicsImageRenderer(size: size, format: format).image { _ in
            image.withTintColor(.black, renderingMode: .alwaysOriginal)
                .draw(at: CGPoint(x: (size.width - image.size.width) / 2, y: (size.height - image.size.height) / 2))
        }
        let cg = try XCTUnwrap(drawn.cgImage)
        let rows = ink(cg)

        return CGFloat(rows.upperBound - rows.lowerBound + 1) / 3
    }

    private func ink(_ cg: CGImage) -> ClosedRange<Int> {
        let width = cg.width
        var bytes = [UInt8](repeating: 0, count: width * cg.height * 4)
        let context = CGContext(
            data: &bytes, width: width, height: cg.height, bitsPerComponent: 8, bytesPerRow: width * 4,
            space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        )

        context?.draw(cg, in: CGRect(x: 0, y: 0, width: width, height: cg.height))

        let inked = (0..<cg.height).filter { row in
            (0..<width).contains { bytes[(row * width + $0) * 4 + 3] > 40 }
        }

        return (inked.first ?? 0)...(inked.last ?? 0)
    }
}
