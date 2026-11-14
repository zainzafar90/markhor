import XCTest
@testable import Markhor

final class ComposerEditFilesTests: XCTestCase {
    func testAnEditedSendKeepsItsFilesInOrder() {
        let files = [
            AttachmentView(attachmentId: "a", name: "one.png", mime: "image/png", isImage: true, size: 10, upload: .ready),
            AttachmentView(attachmentId: "b", name: "two.pdf", mime: "application/pdf", isImage: false, size: 20, upload: .ready),
        ]
        let staged = stagedAgain(files)

        XCTAssertEqual(staged.map(\.id), ["a", "b"])
        XCTAssertEqual(staged.map(\.isImage), [true, false])
        XCTAssertEqual(staged.map(\.name), ["one.png", "two.pdf"])
    }

    func testNoFilesStagesNothing() {
        XCTAssertTrue(stagedAgain([]).isEmpty)
    }
}
