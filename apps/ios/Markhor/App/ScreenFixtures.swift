import UIKit
import UserNotifications

@MainActor
enum ScreenFixtures {
    static func run(_ requested: String?, root: RootViewController) async {
        guard var name = requested else {
            return
        }

        if name.hasSuffix("@landscape") {
            name = String(name.dropLast("@landscape".count))
            root.view.window?.windowScene?.requestGeometryUpdate(.iOS(interfaceOrientations: .landscapeRight))
        }

        _ = await root.model.refresh()
        root.model.pull(.inbox)

        if name.hasPrefix("chat-") {
            await ChatScreenFixtures.run(name, root: root)
            return
        }

        if name.hasPrefix("chat:") {
            chat(String(name.dropFirst(5)), root)
            return
        }

        switch name {
        case "away", "catch-up": awayFixture(name, root)
        case "notify": notifyFixture(root)
        case "pair": root.showPair(locked: false)
        case "usage": root.showUsage()
        case "settings": root.showSettings()
        case "new-chat", "new-chat-picker", "new-chat-filled", "new-chat-start": root.showNewChat(fixture: name)
        case "approval-short": review("Dark mode toggle", root)
        case "approval-cap": review("Regenerate the lockfile", root)
        case "question": review("Pick a test runner", root)
        case "approval-long", "approval-long-end": longApproval(root)
        case "approval-fit": fittingApproval(root)
        case "approval-failed": failedApproval(root)
        case "stop": stopConfirm(root)
        default: break
        }
    }

    /* demo only: 134-minute break */
    private static func awayFixture(_ name: String, _ root: RootViewController) {
        root.model.client.demoAway(minutes: 134)
        root.model.pull(.inbox)

        if name == "catch-up" {
            root.startCatchUp()
        }
    }

    /* demo only: asks permission, then notifies */
    private static func notifyFixture(_ root: RootViewController) {
        let client = root.model.client

        Task {
            _ = try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert])

            let alerts = ((try? await client.backgroundCheck()) ?? []).filter(\.failed)
            let accepted = await AttentionNotices.post(alerts, after: 4)

            _ = accepted.first.map { client.confirmTold(pairingId: $0.pairingId, keys: accepted.map(\.key)) }
        }
    }

    /* "chat:4" opens demo chat c004 */
    static func chat(_ tag: String, _ root: RootViewController) {
        let suffix = "c" + String(repeating: "0", count: max(0, 3 - tag.count)) + tag
        let all = root.model.snapshot.cards + root.model.snapshot.shelf
        let id = all.first { $0.id.hasSuffix(suffix) }?.id ?? tag

        root.openChat(id: id)
    }

    private static func review(_ title: String, _ root: RootViewController) {
        let all = root.model.snapshot.cards + root.model.snapshot.shelf

        if let card = all.first(where: { $0.title == title }) {
            root.review(card)
        }
    }

    private static func failedApproval(_ root: RootViewController) {
        let card = root.model.snapshot.cards.first { $0.title == "Dark mode toggle" }
        let viewModel = ApprovalViewModel(
            model: root.model, conversationId: "fixture-missing", approvalId: card?.ask?.approvalId
        )

        root.show(ApprovalSheet(viewModel: viewModel, model: root.model, close: { [weak root] in root?.dismissSheet() }))
    }

    private static func stopConfirm(_ root: RootViewController) {
        let all = root.model.snapshot.cards

        if let card = all.first(where: { $0.status == .working }) {
            root.deck?.confirmStop(card)
        }
    }

    private static func fittingApproval(_ root: RootViewController) {
        let detail = ApprovalDetail(
            conversationId: "fixture", approvalId: "fixture", chatTitle: "what do we have here",
            projectName: "deesign", agent: .claude, toolName: "Bash", summary: ApprovalFixtureText.fits,
            summaryBytes: UInt32(ApprovalFixtureText.fits.utf8.count), canAllow: true, allowBlocked: nil
        )
        let viewModel = ApprovalViewModel(model: root.model, conversationId: "fixture", preset: detail)

        root.show(
            ApprovalSheet(viewModel: viewModel, model: root.model, close: { [weak root] in root?.dismissSheet() }),
            detents: [.medium(), .large()]
        )
    }

    private static func longApproval(_ root: RootViewController) {
        let detail = ApprovalDetail(
            conversationId: "fixture", approvalId: "fixture", chatTitle: "Dark mode toggle",
            projectName: "markhor", agent: .claude, toolName: "Bash", summary: ApprovalFixtureText.long,
            summaryBytes: UInt32(ApprovalFixtureText.long.utf8.count), canAllow: true, allowBlocked: nil
        )
        let viewModel = ApprovalViewModel(model: root.model, conversationId: "fixture", preset: detail)

        root.show(ApprovalSheet(viewModel: viewModel, model: root.model, close: { [weak root] in root?.dismissSheet() }))
    }
}
