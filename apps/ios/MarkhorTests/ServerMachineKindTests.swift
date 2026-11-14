import XCTest
@testable import Markhor

final class ServerMachineKindTests: XCTestCase {
    func testAMacNameIsALaptop() {
        XCTAssertEqual(ServerMachineKind.of(name: "MacBook-Pro-ZZ"), .laptop)
        XCTAssertEqual(ServerMachineKind.of(name: "Mac"), .laptop)
    }

    func testOtherNamesAreServers() {
        XCTAssertEqual(ServerMachineKind.of(name: "VPS"), .server)
        XCTAssertEqual(ServerMachineKind.of(name: "hetzner-1", host: "10.0.0.4"), .server)
    }

    func testTheHostCanNameAMac() {
        XCTAssertEqual(ServerMachineKind.of(name: "Home", host: "macmini.local"), .laptop)
    }

    func testNothingKnownIsNeutral() {
        XCTAssertEqual(ServerMachineKind.of(name: ""), .unknown)
        XCTAssertEqual(ServerMachineKind.unknown.symbol, "desktopcomputer")
    }

    func testSymbols() {
        XCTAssertEqual(ServerMachineKind.laptop.symbol, "laptopcomputer")
        XCTAssertEqual(ServerMachineKind.server.symbol, "server.rack")
    }
}
