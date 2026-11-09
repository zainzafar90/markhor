import Foundation
import os

/* run with -selftest */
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
        [
            ("one-start", oneStart()), ("anchor-held", anchorHeld()), ("anchor-ignores-dead-sheet", deadSheet()),
            ("choices-reset", choicesReset()), ("choice-menus", choiceMenus()),
        ]
    }

    private static func choicesReset() -> Bool {
        let first = NewChatScope(serverId: "a", ticket: "t", agent: .claude, projectId: "p")
        var agent = first
        var project = first
        var server = first
        var ticket = first
        var acp = first

        agent.agent = .codex
        project.projectId = "q"
        server.serverId = "b"
        ticket.ticket = "u"
        acp.acpAgent = "devin"

        return first.keepsBranches(in: agent) && !first.keepsModels(in: agent)
            && first.keepsModels(in: project) && !first.keepsBranches(in: project)
            && !first.keepsModels(in: server) && !first.keepsBranches(in: server)
            && !first.keepsModels(in: ticket) && !first.keepsBranches(in: ticket)
            && !first.keepsModels(in: acp) && first.keepsBranches(in: acp)
    }

    private static func choiceMenus() -> Bool {
        let fast = ModelOption(id: "m1", label: "Fast", isDefault: true, efforts: [], defaultEffort: nil)
        let deep = ModelOption(id: "m2", label: "Deep", isDefault: false, efforts: [], defaultEffort: nil)
        let main = BranchOption(name: "main", isRemote: false, isCurrent: true, isDefault: true)
        let list = BranchList(current: "main", startsFrom: "main", branches: [main])
        let detached = BranchList(current: nil, startsFrom: nil, branches: [main])

        return !NewChatChoiceRules.offersModels([fast])
            && NewChatChoiceRules.offersModels([deep])
            && NewChatChoiceRules.offersModels([fast, deep])
            && NewChatChoiceRules.isPicked(fast, picked: nil)
            && !NewChatChoiceRules.isPicked(deep, picked: nil)
            && NewChatChoiceRules.isPicked(deep, picked: "m2")
            && NewChatChoiceRules.modelTitle([fast, deep], picked: nil) == "Fast"
            && !NewChatChoiceRules.offersBranches(list)
            && !NewChatChoiceRules.offersBranches(nil)
            && NewChatChoiceRules.offersBranches(detached)
            && NewChatChoiceRules.modelTitle([deep], picked: nil) == "Default"
            && clashingBranchNames()
    }

    private static func clashingBranchNames() -> Bool {
        let local = BranchOption(name: "origin/x", isRemote: false, isCurrent: false, isDefault: false)
        let remote = BranchOption(name: "origin/x", isRemote: true, isCurrent: false, isDefault: false)
        let other = BranchOption(name: "origin/y", isRemote: true, isCurrent: false, isDefault: false)
        let shown = NewChatChoiceRules.menuBranches([remote, local, other])

        return shown.count == 2 && shown.contains { $0.name == "origin/x" && !$0.isRemote }
            && shown.contains { $0.name == "origin/y" }
    }

    private static func oneStart() -> Bool {
        var gate = NewChatStartGate()
        let first = gate.begin()
        let second = gate.begin()

        gate.release()

        return first && !second && gate.begin()
    }

    /* closure alone keeps the anchor alive */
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

    /* no sheet: a finish opens no chat */
    private static func deadSheet() -> Bool {
        var opened = false
        let anchor = SheetAnchor()

        anchor.completion { _ in opened = true }("c1")

        return !opened
    }
}
