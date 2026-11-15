import XCTest
@testable import Markhor

final class ChatArtifactsRulesTests: XCTestCase {
    private func entry(caption: String? = nil, folder: String = "", kind: FileCardKind = .image, size: UInt64 = 10, page: Bool = false) -> ArtifactEntry {
        ArtifactEntry(path: "\(folder)/a.png", name: "a.png", folder: folder, kind: kind, size: size, page: page, edited: false, caption: caption, from: "Make a chart", rowKey: "c")
    }

    func testChipTitleAndLabel() {
        XCTAssertEqual(ChatArtifactsRules.chipTitle(count: 5), "Artifacts · 5")
        XCTAssertEqual(ChatArtifactsRules.chipLabel(count: 1), "Artifacts, 1 item")
        XCTAssertEqual(ChatArtifactsRules.chipLabel(count: 5), "Artifacts, 5 items")
    }

    func testDetailPrefersCaptionThenFolder() {
        XCTAssertEqual(ChatArtifactsRules.detail(entry(caption: "Login", folder: "shots")), "Login")
        XCTAssertEqual(ChatArtifactsRules.detail(entry(folder: "shots")), "shots")
        XCTAssertNil(ChatArtifactsRules.detail(entry()))
    }

    func testRowReadsNameKindCaptionAndGone() {
        XCTAssertEqual(ChatArtifactsRules.rowLabel(entry(caption: "Login"), gone: false), "a.png, image, Login")
        XCTAssertEqual(ChatArtifactsRules.rowLabel(entry(kind: .file), gone: true), "a.png, file, not available")
    }

    func testAPageReadsAsAPage() {
        XCTAssertEqual(ChatArtifactsRules.rowLabel(entry(kind: .file, page: true), gone: false), "a.png, page")
    }

    func testBigImagesAreGoneByRule() {
        XCTAssertTrue(ChatArtifactsRules.goneByRule(entry(size: ChatFileCardRules.maxImageBytes + 1)))
        XCTAssertFalse(ChatArtifactsRules.goneByRule(entry(kind: .file, size: ChatFileCardRules.maxImageBytes + 1)))
    }

    func testAShortChipGrowsToFortyFourPoints() {
        let hit = ChatArtifactsRules.hitFrame(CGRect(x: 0, y: 0, width: 100, height: 30))

        XCTAssertEqual(hit.height, 44)
        XCTAssertEqual(ChatArtifactsRules.hitFrame(CGRect(x: 0, y: 0, width: 100, height: 50)).height, 50)
    }

    func testJumpHintNamesTheTurn() {
        XCTAssertEqual(ChatArtifactsRules.jumpHint(from: entry().from), "From: Make a chart")
        XCTAssertNil(ChatArtifactsRules.jumpHint(from: nil))
    }

    private func changed(created: Bool = false, additions: UInt32? = 84, deletions: UInt32? = 21) -> ChangedEntry {
        ChangedEntry(path: "src/a.ts", name: "a.ts", folder: "src", created: created, additions: additions, deletions: deletions, rowKey: nil, from: nil)
    }

    func testAChangedRowReadsNameKindAndCounts() {
        XCTAssertEqual(ChatArtifactsRules.changedLabel(changed()), "a.ts, edited, 84 added, 21 removed")
        XCTAssertEqual(ChatArtifactsRules.changedLabel(changed(created: true)), "a.ts, created")
        XCTAssertEqual(ChatArtifactsRules.changedLabel(changed(additions: nil, deletions: nil)), "a.ts, edited")
    }

    func testAnEditedShownFileSaysSo() {
        var shown = entry(kind: .file)

        shown.edited = true
        XCTAssertEqual(ChatArtifactsRules.rowLabel(shown, gone: false), "a.png, file, edited")
    }

    func testTheOverflowLineCountsFiles() {
        XCTAssertEqual(ChatArtifactsRules.moreChanged(1), "1 more changed file in Changes")
        XCTAssertEqual(ChatArtifactsRules.moreChanged(5), "5 more changed files in Changes")
    }
}
