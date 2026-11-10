import XCTest
@testable import Markhor

final class ChatInspectorTests: XCTestCase {
    private func settings(plan: Bool = true) -> ChatSettingsView {
        ChatSettingsView(
            agent: .claude, acpAgent: nil, model: "default", modelLabel: "Opus", effort: "high", permission: .ask,
            permissionOptions: [PermissionOption(kind: .ask, label: "Ask first", detail: "")],
            plan: plan, fastMode: nil, thinking: nil, revision: 1, canChange: true
        )
    }

    func testRowsNameTheSettings() {
        let rows = ChatInspectorRows.make(header: nil, settings: settings())

        XCTAssertEqual(rows.first { $0.label == "Effort" }?.value, "High")
        XCTAssertEqual(rows.first { $0.label == "Permission" }?.value, "Ask first")
        XCTAssertEqual(rows.first { $0.label == "Plan mode" }?.value, "On")
        XCTAssertNil(rows.first { $0.label == "Context used" })
    }

    func testPaneNeedsRoomForTheChat() {
        XCTAssertFalse(TabletDetailViewController.showsPane(width: 600))
        XCTAssertTrue(TabletDetailViewController.showsPane(width: 800))
    }

    func testDiagnosticsListVersionsOnly() {
        XCTAssertEqual(
            SettingsDiagnostics.text(app: "1.2", core: "0.9", system: "26.0", device: "iPad"),
            "Markhor 1.2\nCore 0.9\niOS 26.0\nDevice iPad"
        )
    }
}
