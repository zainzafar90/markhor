import SwiftUI
import XCTest
@testable import Markhor

final class FileFindTests: XCTestCase {
    func testMatchIgnoresCaseAndFindsEveryOccurrence() {
        let found = FileFind.matches(in: ["Foo foo", "bar", "FOO"], query: "foo")

        XCTAssertEqual(found, [FindMatch(line: 0, start: 0), FindMatch(line: 0, start: 4), FindMatch(line: 2, start: 0)])
    }

    func testEmptyQueryAndMissesFindNothing() {
        XCTAssertTrue(FileFind.matches(in: ["a"], query: "").isEmpty)
        XCTAssertTrue(FileFind.matches(in: ["a"], query: "z").isEmpty)
    }

    func testOccurrencesDoNotOverlap() {
        XCTAssertEqual(FileFind.matches(in: ["aaa"], query: "aa").count, 1)
    }

    func testMatchCountIsCapped() {
        let lines = Array(repeating: "x", count: FileFind.maxMatches + 10)

        XCTAssertEqual(FileFind.matches(in: lines, query: "x").count, FileFind.maxMatches)
    }

    func testStepsWrapAround() {
        XCTAssertEqual(FileFind.next(2, of: 3), 0)
        XCTAssertEqual(FileFind.previous(0, of: 3), 2)
        XCTAssertEqual(FileFind.next(0, of: 0), 0)
        XCTAssertEqual(FileFind.previous(0, of: 0), 0)
    }

    func testAnchorTracksMatchColumnAndCentersLine() {
        let lines = [String(repeating: "a", count: 90) + "foo" + String(repeating: "b", count: 7)]

        XCTAssertEqual(FileFind.anchor(for: FindMatch(line: 0, start: 90), lines: lines), UnitPoint(x: 0.9, y: 0.5))
        XCTAssertEqual(FileFind.anchor(for: FindMatch(line: 0, start: 0), lines: lines), UnitPoint(x: 0, y: 0.5))
        let tabbed = [String(repeating: "\t", count: 40) + "needle"]

        XCTAssertEqual(FileFind.anchor(for: FindMatch(line: 0, start: 40), lines: tabbed).x, 160.0 / 166.0, accuracy: 0.0001)
        XCTAssertEqual(FileFind.anchor(for: FindMatch(line: 5, start: 3), lines: lines), .center)
    }
}
