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
        case "inbox-scrolled": await scrollInbox(root)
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
        case "server-lost": serverLost(root)
        case "server-offline": serverOffline(root)
        case "bar": root.model.notice = "Updating"
        case "new-chat-offline":
            serverOffline(root)
            root.showNewChat(fixture: "new-chat-picker")
        default: break
        }
    }

    /* demo only: VPS goes while chat open */
    private static func serverLost(_ root: RootViewController) {
        let cards = root.model.snapshot.cards

        guard let card = cards.first(where: { $0.serverId != "primary" }) else {
            return
        }

        root.openChat(serverId: card.serverId, id: card.id)

        Task {
            try? await Task.sleep(for: .seconds(1.5))
            try? root.model.fleet.remove(serverId: card.serverId)
            root.model.pull(.connection)
            root.model.pull(.inbox)
        }
    }

    /* demo only */
    private static func serverOffline(_ root: RootViewController) {
        root.model.servers.last.map { root.model.fleet.demoOffline(serverId: $0.id) }
    }

    /* demo only: 134-minute break */
    private static func awayFixture(_ name: String, _ root: RootViewController) {
        root.model.fleet.servers().forEach { root.model.fleet.client(serverId: $0.id)?.demoAway(minutes: 134) }
        root.model.pull(.inbox)

        if name == "catch-up" {
            root.startCatchUp()
        }
    }

    /* demo only: asks permission, then notifies */
    private static func notifyFixture(_ root: RootViewController) {
        let fleet = root.model.fleet

        Task {
            _ = try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert])

            let alerts = ((try? await fleet.backgroundCheck()) ?? []).filter(\.failed)
            let accepted = await AttentionNotices.post(alerts, after: 4)

            _ = accepted.first.map { fleet.confirmTold(pairingId: $0.pairingId, keys: accepted.map(\.key)) }
        }
    }

    /* "chat:4" opens demo chat c004 */
    static func chat(_ tag: String, _ root: RootViewController) {
        let suffix = "c" + String(repeating: "0", count: max(0, 3 - tag.count)) + tag
        let all = root.model.snapshot.cards + root.model.snapshot.shelf
        let card = all.first { $0.id.hasSuffix(suffix) }
        let id = card?.id ?? tag

        root.openChat(serverId: card?.serverId ?? root.model.firstServerId, id: id)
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
            model: root.model, serverId: root.model.firstServerId, conversationId: "fixture-missing", approvalId: card?.ask?.approvalId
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
            summaryBytes: UInt32(ApprovalFixtureText.fits.utf8.count), origin: "Explore", canAllow: true, allowBlocked: nil
        )
        let viewModel = ApprovalViewModel(model: root.model, serverId: root.model.firstServerId, conversationId: "fixture", preset: detail)

        root.show(
            ApprovalSheet(viewModel: viewModel, model: root.model, close: { [weak root] in root?.dismissSheet() }),
            detents: [.medium(), .large()]
        )
    }

    private static func longApproval(_ root: RootViewController) {
        let detail = ApprovalDetail(
            conversationId: "fixture", approvalId: "fixture", chatTitle: "Dark mode toggle",
            projectName: "markhor", agent: .claude, toolName: "Bash", summary: ApprovalFixtureText.long,
            summaryBytes: UInt32(ApprovalFixtureText.long.utf8.count), origin: nil, canAllow: true, allowBlocked: nil
        )
        let viewModel = ApprovalViewModel(model: root.model, serverId: root.model.firstServerId, conversationId: "fixture", preset: detail)

        root.show(ApprovalSheet(viewModel: viewModel, model: root.model, close: { [weak root] in root?.dismissSheet() }))
    }

    /* lets rows slide under the floating header */
    private static func scrollInbox(_ root: RootViewController) async {
        try? await Task.sleep(nanoseconds: 600_000_000)

        guard let list = root.deck?.collectionView else {
            return
        }

        list.setContentOffset(CGPoint(x: 0, y: list.contentOffset.y + 90), animated: false)
    }
}
