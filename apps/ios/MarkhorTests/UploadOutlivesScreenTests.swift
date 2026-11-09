import XCTest
@testable import Markhor

@MainActor
final class UploadOutlivesScreenTests: XCTestCase {
    func testAnUploadThatOutlivesItsScreenFinishesInTheRebuiltChat() async throws {
        let model = try AppModel(options: LaunchOptions(arguments: ["-demo"]))

        _ = await model.refresh()
        model.pull(.inbox)

        let card = try XCTUnwrap(model.snapshot.cards.first)
        let old = try ChatViewModel(model: model, serverId: card.serverId, conversationId: card.id)
        let rebuilt = try ChatViewModel(model: model, serverId: card.serverId, conversationId: card.id)
        var problems: [String] = []

        old.onProblem = { problems.append($0) }
        old.attach([.bytes(Data([1, 2, 3]), name: "notes.txt", mime: "text/plain")])
        rebuilt.resume(old.carried())

        let deadline = Date().addingTimeInterval(5)

        while rebuilt.staged.isEmpty, Date() < deadline {
            try await Task.sleep(nanoseconds: 50_000_000)
        }

        XCTAssertEqual(rebuilt.staged.map(\.name), ["notes.txt"])
        XCTAssertTrue(old.staged.isEmpty)
        XCTAssertTrue(problems.isEmpty)
    }

    func testARebuiltChatStaysBlockedWhileAnEditDiscards() async throws {
        let model = try AppModel(options: LaunchOptions(arguments: ["-demo"]))

        _ = await model.refresh()
        model.pull(.inbox)

        let card = try XCTUnwrap(model.snapshot.cards.first)
        let old = try ChatViewModel(model: model, serverId: card.serverId, conversationId: card.id)
        let rebuilt = try ChatViewModel(model: model, serverId: card.serverId, conversationId: card.id)

        old.text = "hello"
        old.recovering = true
        rebuilt.resume(old.carried())

        XCTAssertTrue(rebuilt.recovering)
        XCTAssertFalse(rebuilt.composer.canSend)
    }
}
