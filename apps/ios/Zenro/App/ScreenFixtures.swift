import UIKit

/* -screen <name> opens one screen over the demo data, for captures */
@MainActor
enum ScreenFixtures {
    static func run(_ name: String?, root: RootViewController) async {
        guard let name else {
            return
        }

        _ = await root.model.refresh()
        root.model.pull(.inbox)

        switch name {
        case "pair": root.showPair(locked: false)
        case "usage": root.showUsage()
        case "settings": root.showSettings()
        case "approval-short": review("Dark mode toggle", root)
        case "approval-cap": review("Regenerate the lockfile", root)
        case "question": review("Pick a test runner", root)
        case "approval-long", "approval-long-end": longApproval(root)
        default: break
        }
    }

    private static func review(_ title: String, _ root: RootViewController) {
        let all = root.model.snapshot.cards + root.model.snapshot.shelf

        if let card = all.first(where: { $0.title == title }) {
            root.review(card)
        }
    }

    private static func longApproval(_ root: RootViewController) {
        let detail = ApprovalDetail(
            conversationId: "fixture", approvalId: "fixture", chatTitle: "Dark mode toggle",
            projectName: "zenro", agent: .claude, toolName: "Bash", summary: ApprovalFixtureText.long,
            summaryBytes: UInt32(ApprovalFixtureText.long.utf8.count), canAllow: true, allowBlocked: nil
        )
        let viewModel = ApprovalViewModel(model: root.model, conversationId: "fixture", preset: detail)

        root.show(ApprovalSheet(viewModel: viewModel, model: root.model, close: { [weak root] in root?.dismissSheet() }))
    }
}
