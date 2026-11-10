import Foundation
import os

/* run with -selftest */
@MainActor
enum ChatSettingsSelfTest {
    private static let log = Logger(subsystem: "local.markhor.mobile", category: "selftest")

    static func run() {
        let failures = checks().filter { !$0.passed }.map(\.name)

        if failures.isEmpty {
            log.notice("chat-settings selftest pass")
        } else {
            log.error("chat-settings selftest FAIL \(failures.joined(separator: ","), privacy: .public)")
        }
    }

    private static func settings(_ agent: AgentKind = .claude) -> ChatSettingsView {
        ChatSettingsView(
            agent: agent,
            acpAgent: nil,
            model: "default",
            modelLabel: "Sonnet 5.5",
            effort: "default",
            permission: .ask,
            permissionOptions: [],
            plan: false,
            fastMode: nil,
            thinking: nil,
            revision: 1,
            canChange: true
        )
    }

    private static func draft(_ agents: [AgentKind], blocked: String? = nil) -> ChatSettingsDraft {
        ChatSettingsDraft(settings: settings(), models: nil, agents: agents, blockReason: blocked)
    }

    private static func checks() -> [(name: String, passed: Bool)] {
        [
            ("one agent hides the panel", !draft([.claude]).showsAgents),
            ("two agents show the panel", draft([.claude, .codex]).showsAgents),
            ("an acp chat lists itself first", acpDraft().agents == [.acp, .claude, .codex]),
            ("an acp chat can switch away", acpDraft().showsAgents),
            ("installed acp agents follow the built-in ones", acpRows()),
            ("an acp pick sends its id", acpPick()),
            ("no edits do nothing", draft([.claude, .codex]).action == .none),
            ("another agent switches", switchAction() == .switchAgent(AgentPick(agent: .codex), model: nil)),
            ("same agent changes", sameAgentAction()),
            ("going back cancels the switch", backAction() == .none),
            ("a blocked sheet cannot pick", blockedPick()),
            ("the old agent offers undo", undoRow()),
            ("undo sends the old model", undoAction() == .switchAgent(AgentPick(agent: .claude), model: "opus")),
            ("browsing another agent keeps the effort", keptEffort()),
            ("the reason names a turn", ChatSettingsDraft.reason(offline: false, busy: true) == ChatSettingsDraft.waitForTurn),
            ("no reason when idle", ChatSettingsDraft.reason(offline: false, busy: false) == nil),
            ("two providers make two titled groups", providerGroups()),
        ]
    }

    private static func providerGroups() -> Bool {
        func option(_ id: String) -> ModelOption {
            ModelOption(id: id, label: id, isDefault: false, efforts: [], defaultEffort: nil)
        }

        let mixed = ModelProviderGroups.groups([option("anthropic/a"), option("openai/b"), option("anthropic/c")])
        let single = ModelProviderGroups.groups([option("anthropic/a"), option("anthropic/c")])
        let plain = ModelProviderGroups.groups([option("a"), option("b")])

        return mixed.map(\.title) == ["Anthropic", "Openai"] && mixed[0].models.count == 2
            && single.count == 1 && single[0].title == nil && plain.count == 1
    }

    private static func keptEffort() -> Bool {
        let draft = draft([.claude, .codex])
        let option = ModelOption(id: "m", label: "M", isDefault: false, efforts: ["low"], defaultEffort: nil)

        draft.effort = "high"
        draft.pick(agent: .codex)
        draft.pick(model: option)
        draft.pick(agent: .claude)

        return draft.effort == "high"
    }

    private static func acpDraft() -> ChatSettingsDraft {
        ChatSettingsDraft(settings: settings(.acp), models: nil, agents: [.claude, .codex], blockReason: nil)
    }

    private static func acpRows() -> Bool {
        let acp = [AcpAgentOption(id: "gemini", label: "Gemini")]
        let draft = ChatSettingsDraft(settings: settings(), models: nil, agents: [.claude, .codex], acp: acp, blockReason: nil)

        return draft.picks.map(\.label) == ["Claude", "Codex", "Gemini"]
    }

    private static func acpPick() -> Bool {
        let acp = [AcpAgentOption(id: "gemini", label: "Gemini")]
        let draft = ChatSettingsDraft(settings: settings(), models: nil, agents: [.claude], acp: acp, blockReason: nil)

        draft.pick(AgentPick(agent: .acp, acp: "gemini"))

        return draft.action == .switchAgent(AgentPick(agent: .acp, acp: "gemini"), model: nil)
    }

    private static func switchAction() -> ChatSettingsAction {
        let draft = draft([.claude, .codex])

        draft.pick(agent: .codex)

        return draft.action
    }

    private static func sameAgentAction() -> Bool {
        let draft = draft([.claude, .codex])

        draft.plan = true

        if case .change = draft.action {
            return true
        }

        return false
    }

    private static func backAction() -> ChatSettingsAction {
        let draft = draft([.claude, .codex])

        draft.pick(agent: .codex)
        draft.pick(agent: .claude)

        return draft.action
    }

    private static func blockedPick() -> Bool {
        let draft = draft([.claude, .codex], blocked: "busy")

        draft.pick(agent: .codex)

        return draft.pickedAgent == .claude
    }

    private static func undoRow() -> Bool {
        let draft = draft([.claude, .codex])

        draft.pending = PendingSwitchView(agent: .codex, acpAgent: nil, model: "gpt-5.5")

        return draft.isUndo(AgentPick(agent: .codex)) && !draft.isUndo(AgentPick(agent: .claude))
    }

    private static func undoAction() -> ChatSettingsAction {
        let moved = ChatSettingsDraft(settings: settings(.codex), models: nil, agents: [.claude, .codex], blockReason: nil)

        moved.pending = PendingSwitchView(agent: .claude, acpAgent: nil, model: "opus")
        moved.pick(agent: .claude)

        return moved.action
    }
}
