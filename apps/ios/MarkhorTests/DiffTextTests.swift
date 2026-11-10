import XCTest
@testable import Markhor

final class DiffTextTests: XCTestCase {
    func testPathSplitsIntoNameAndFolder() {
        XCTAssertEqual(DiffText.fileName("src/app/main.rs"), "main.rs")
        XCTAssertEqual(DiffText.folder("src/app/main.rs"), "src/app")
        XCTAssertNil(DiffText.folder("README.md"))
    }

    func testBinaryAndTooLargePatchesGetAClearNote() {
        XCTAssertEqual(DiffText.note(.binary), "Binary file. No preview.")
        XCTAssertTrue(DiffText.note(.tooLarge(bytes: 300_000))?.hasPrefix("Too large to show here") == true)
    }

    func testTextPatchHasNoNoteUnlessEmpty() {
        let line = DiffLine(kind: .add, text: "+x")

        XCTAssertNil(DiffText.note(.text(lines: [line])))
        XCTAssertNotNil(DiffText.note(.text(lines: [])))
    }

    func testSummaryCountsFilesAndFlagsTruncation() {
        let file = DiffFileView(path: "a", oldPath: nil, state: .added, additions: 1, deletions: 0, patch: .binary)
        let one = DiffView(branch: nil, baseBranch: "main", truncated: false, files: [file])
        let many = DiffView(branch: nil, baseBranch: "main", truncated: true, files: [file, file])

        XCTAssertEqual(DiffText.summary(one), "1 file changed against main")
        XCTAssertEqual(DiffText.summary(many), "2 files changed against main. Showing the first part.")
    }

    func testTabsBecomeSpaces() {
        XCTAssertEqual(DiffText.tabsToSpaces("\tx"), "    x")
    }
}
