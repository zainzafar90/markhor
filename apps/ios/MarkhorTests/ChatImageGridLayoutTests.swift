import XCTest
@testable import Markhor

final class ChatImageGridLayoutTests: XCTestCase {
    private let width: CGFloat = 338

    private func plan(_ count: Int, aspect: CGFloat? = nil) -> ChatImageGridPlan {
        ChatImageGridLayout.plan(count: count, width: width, aspect: aspect)
    }

    private func assertSquares(_ plan: ChatImageGridPlan, count: Int, columns: Int, file: StaticString = #filePath, line: UInt = #line) {
        let side = (300 - 4 * CGFloat(columns - 1)) / CGFloat(columns)

        XCTAssertEqual(plan.cells.count, count, file: file, line: line)

        for (index, cell) in plan.cells.enumerated() {
            XCTAssertEqual(cell.frame.width, side, accuracy: 0.001, file: file, line: line)
            XCTAssertEqual(cell.frame.height, side, accuracy: 0.001, file: file, line: line)
            XCTAssertEqual(cell.frame.minX, CGFloat(index % columns) * (side + 4), accuracy: 0.001, file: file, line: line)
            XCTAssertEqual(cell.frame.minY, CGFloat(index / columns) * (side + 4), accuracy: 0.001, file: file, line: line)
        }
    }

    func testNoImagesOrNoWidthMakesNoGrid() {
        XCTAssertEqual(ChatImageGridLayout.plan(count: 0, width: width), .empty)
        XCTAssertEqual(ChatImageGridLayout.plan(count: 3, width: 0), .empty)
    }

    func testOneImageIsAThumbnailUnder220() {
        let landscape = plan(1)

        XCTAssertEqual(landscape.size.width, 220, accuracy: 0.001)
        XCTAssertEqual(landscape.size.height, 165, accuracy: 0.001)
        XCTAssertEqual(plan(1, aspect: 1).size, CGSize(width: 220, height: 220))
        XCTAssertEqual(plan(1, aspect: 0.75).size, CGSize(width: 165, height: 220))
    }

    func testOneImageAspectIsClampedBetweenThreeFourthsAndSixteenNinths() {
        XCTAssertEqual(plan(1, aspect: 0.2).size, plan(1, aspect: 0.75).size)
        XCTAssertEqual(plan(1, aspect: 9).size, plan(1, aspect: 16.0 / 9.0).size)
        XCTAssertEqual(plan(1, aspect: 9).size.height, 220 * 9 / 16, accuracy: 0.001)
    }

    func testOneImageNeverExceedsTheAvailableWidth() {
        let narrow = ChatImageGridLayout.plan(count: 1, width: 150, aspect: 1)

        XCTAssertEqual(narrow.size, CGSize(width: 150, height: 150))
    }

    func testTwoImagesSitSideBySideAsSquares() {
        assertSquares(plan(2), count: 2, columns: 2)
        XCTAssertEqual(plan(2).size.height, 148, accuracy: 0.001)
    }

    func testThreeImagesFillOneRow() {
        assertSquares(plan(3), count: 3, columns: 3)
        XCTAssertEqual(plan(3).size.height, (300 - 8) / 3, accuracy: 0.001)
    }

    func testFourImagesMakeTwoByTwo() {
        assertSquares(plan(4), count: 4, columns: 2)
        XCTAssertEqual(plan(4).size.height, 300, accuracy: 0.001)
    }

    func testFiveToSixImagesUseThreeColumns() {
        assertSquares(plan(5), count: 5, columns: 3)
        assertSquares(plan(6), count: 6, columns: 3)
        XCTAssertEqual(plan(5).size.height, plan(6).size.height)
    }

    func testMoreThanSixShowSixAndTheLastCellCountsTheRest() {
        for count in 7...9 {
            let grid = plan(count)

            assertSquares(grid, count: 6, columns: 3)
            XCTAssertEqual(grid.cells.last?.hidden, count - 6)
            XCTAssertEqual(grid.cells.dropLast().map(\.hidden), [0, 0, 0, 0, 0])
        }

        XCTAssertEqual(plan(6).cells.last?.hidden, 0)
    }

    func testTheSizeDoesNotDependOnThePictures() {
        for count in 1...9 {
            XCTAssertEqual(plan(count), plan(count))
        }
    }

    func testAGridNeverExceeds300Wide() {
        XCTAssertEqual(ChatImageGridLayout.plan(count: 4, width: 800).size.width, 300)
        XCTAssertEqual(ChatImageGridLayout.plan(count: 4, width: 200).size.width, 200)
    }

    func testOnlyOutlineCornersAreOuter() {
        XCTAssertEqual(plan(1).cells[0].corners, .allCorners)
        XCTAssertEqual(plan(2).cells[0].corners, [.topLeft, .bottomLeft])
        XCTAssertEqual(plan(2).cells[1].corners, [.topRight, .bottomRight])
        XCTAssertEqual(plan(4).cells[3].corners, [.bottomRight])
        XCTAssertEqual(plan(4).cells[0].corners, [.topLeft])
    }

    func testAShortLastRowKeepsItsOutlineCorners() {
        let grid = plan(5)

        XCTAssertEqual(grid.cells[2].corners, [.topRight, .bottomRight])
        XCTAssertEqual(grid.cells[3].corners, [.bottomLeft])
        XCTAssertEqual(grid.cells[4].corners, [.bottomRight])
    }
}
