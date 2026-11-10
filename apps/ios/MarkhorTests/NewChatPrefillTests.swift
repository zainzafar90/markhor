import XCTest
@testable import Markhor

final class NewChatPrefillTests: XCTestCase {
    private func parse(_ link: String) -> NewChatPrefill? {
        URL(string: link).flatMap(NewChatPrefill.init(url:))
    }

    func testPromptAndProjectAreRead() {
        let found = parse("markhor://new?prompt=fix%20the%20bug&project=web")

        XCTAssertEqual(found?.prompt, "fix the bug")
        XCTAssertEqual(found?.project, "web")
    }

    func testOtherHostsAreNotNewChatLinks() {
        XCTAssertNil(parse("markhor://chat/abc"))
    }

    func testPromptIsCappedAndStripped() {
        let long = String(repeating: "a", count: 5_000)

        XCTAssertEqual(parse("markhor://new?prompt=\(long)")?.prompt.count, NewChatPrefill.maxPromptLength)
        XCTAssertEqual(parse("markhor://new?prompt=a%00b%07c")?.prompt, "abc")
    }

    func testMissingPromptIsEmptyAndBlankProjectIsNil() {
        let found = parse("markhor://new?project=%20")

        XCTAssertEqual(found?.prompt, "")
        XCTAssertNil(found?.project)
    }
}
