import XCTest
@testable import Markhor

final class NewChatAcpScopeTests: XCTestCase {
    func testAnotherAcpAgentDropsTheModelListButKeepsBranches() {
        let devin = NewChatScope(serverId: "a", ticket: "t", agent: .acp, acpAgent: "devin", projectId: "p")
        var hermes = devin

        hermes.acpAgent = "hermes"

        XCTAssertFalse(devin.keepsModels(in: hermes))
        XCTAssertTrue(devin.keepsBranches(in: hermes))
        XCTAssertTrue(devin.keepsModels(in: devin))
    }
}
