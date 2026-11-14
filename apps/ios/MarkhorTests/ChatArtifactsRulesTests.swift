import XCTest
@testable import Markhor

final class ChatArtifactsRulesTests: XCTestCase {
    private func entry(caption: String? = nil, folder: String = "", kind: FileCardKind = .image, size: UInt64 = 10, page: Bool = false) -> ArtifactEntry {
        ArtifactEntry(path: "\(folder)/a.png", name: "a.png", folder: folder, kind: kind, size: size, page: page, caption: caption, from: "Make a chart", rowKey: "c")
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
        XCTAssertEqual(ChatArtifactsRules.jumpHint(entry()), "From: Make a chart")
    }
}
