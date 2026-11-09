import XCTest
@testable import Markhor

@MainActor
final class RejectedSendRestoreTests: XCTestCase {
    func testARejectedSendRestoresIntoTheRebuiltChatAndSavesTheDraft() async throws {
        let model = try AppModel(options: LaunchOptions(arguments: ["-demo"]))

        _ = await model.refresh()
        model.pull(.inbox)

        let card = try XCTUnwrap(model.snapshot.cards.first)
        let old = try ChatViewModel(model: model, serverId: card.serverId, conversationId: card.id)
        let rebuilt = try ChatViewModel(model: model, serverId: card.serverId, conversationId: card.id)

        rebuilt.resume(old.carried())
        old.restoreRejected(text: "kept words", staged: [])

        XCTAssertEqual(rebuilt.text, "kept words")
        XCTAssertEqual(rebuilt.core.draft(), "kept words")
        XCTAssertEqual(old.text, "")
    }
}
