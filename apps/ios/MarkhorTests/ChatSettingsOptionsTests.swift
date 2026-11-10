import XCTest
@testable import Markhor

@MainActor
final class ChatSettingsOptionsTests: XCTestCase {
    private let fast = OptionToggle(field: .fastMode, label: "Fast mode", on: false)

    private func draft(toggles: [OptionToggle]) -> ChatSettingsDraft {
        let view = ChatSettingsView(
            agent: .claude, acpAgent: nil, model: "opus", modelLabel: "Opus", effort: "default", permission: .ask,
            permissionOptions: [], plan: false, fastMode: nil, thinking: nil, revision: 1, canChange: true
        )

        return ChatSettingsDraft(settings: view, models: nil, agents: [.claude], blockReason: nil, toggles: { _, _ in toggles })
    }

    func testAFlippedToggleSendsOnlyItsField() {
        let sheet = draft(toggles: [fast])

        sheet.flip(sheet.toggles[0])

        XCTAssertEqual(sheet.optionsChange, OptionsChange(fastMode: true, thinking: nil))
    }

    func testFlippingBackSendsNothing() {
        let sheet = draft(toggles: [fast])

        sheet.flip(sheet.toggles[0])
        sheet.flip(sheet.toggles[0])

        XCTAssertNil(sheet.optionsChange)
    }

    func testNoSupportedToggleShowsNothing() {
        XCTAssertTrue(draft(toggles: []).toggles.isEmpty)
    }
}
