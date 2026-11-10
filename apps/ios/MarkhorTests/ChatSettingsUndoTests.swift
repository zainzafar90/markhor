import XCTest
@testable import Markhor

@MainActor
final class ChatSettingsUndoTests: XCTestCase {
    func testUndoingASwitchAwayFromOpusRestoresOpusInTheForm() {
        let view = ChatSettingsView(
            agent: .codex, acpAgent: nil, model: "default", modelLabel: "GPT", effort: "default", permission: .ask,
            permissionOptions: [], plan: false, fastMode: nil, thinking: nil, revision: 1, canChange: true
        )
        let sheet = ChatSettingsDraft(settings: view, models: nil, agents: [.claude, .codex], blockReason: nil)

        sheet.pending = PendingSwitchView(agent: .claude, acpAgent: nil, model: "opus")
        sheet.pick(agent: .claude)

        XCTAssertEqual(sheet.model, "opus")
        XCTAssertEqual(sheet.action, .switchAgent(AgentPick(agent: .claude), model: "opus"))
    }
}
