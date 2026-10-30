import Foundation
import os

/* run with -selftest; logs one pass or fail line */
enum NewChatSelfTest {
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "selftest")

    @MainActor
    static func run() {
        let failures = checks().filter { !$0.passed }.map(\.name)

        if failures.isEmpty {
            log.notice("new-chat selftest pass")
        } else {
            log.error("new-chat selftest FAIL \(failures.joined(separator: ","), privacy: .public)")
        }
    }

    @MainActor
    private static func checks() -> [(name: String, passed: Bool)] {
        [("one-start", oneStart()), ("anchor-held", anchorHeld()), ("anchor-ignores-dead-sheet", deadSheet())]
    }

    private static func oneStart() -> Bool {
        var gate = NewChatStartGate()
        let first = gate.begin()
        let second = gate.begin()

        gate.release()

        return first && !second && gate.begin()
    }

    /* the closure alone keeps the anchor alive after the caller drops it */
    private static func anchorHeld() -> Bool {
        weak var weakAnchor: SheetAnchor?
        var done: ((String) -> Void)?

        do {
            let anchor = SheetAnchor()

            weakAnchor = anchor
            done = anchor.completion { _ in }
        }

        let kept = weakAnchor != nil

        done = nil

        return kept && weakAnchor == nil
    }

    /* no sheet showing: a finish must not open a chat */
    private static func deadSheet() -> Bool {
        var opened = false
        let anchor = SheetAnchor()

        anchor.completion { _ in opened = true }("c1")

        return !opened
    }
}
