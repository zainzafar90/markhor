/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var model: AppModel?

    func scene(
        _ scene: UIScene,
        willConnectTo session: UISceneSession,
        options connectionOptions: UIScene.ConnectionOptions
    ) {
        guard let windowScene = scene as? UIWindowScene else {
            return
        }

        let window = ActivityWindow(windowScene: windowScene)

        window.onInput = { [weak self] in self?.model?.noteInput() }

        window.overrideUserInterfaceStyle = R4Theme.interfaceStyle
        window.rootViewController = makeRoot()
        window.makeKeyAndVisible()
        self.window = window
        connectionOptions.urlContexts.forEach(open)

        if let item = connectionOptions.shortcutItem {
            perform(item)
        }

        NotificationCenter.default.addObserver(
            self, selector: #selector(themeChanged), name: R4Theme.didChange, object: nil
        )
    }

    func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) {
        contexts.forEach(open)
    }

    func windowScene(
        _ windowScene: UIWindowScene,
        performActionFor shortcutItem: UIApplicationShortcutItem,
        completionHandler: @escaping (Bool) -> Void
    ) {
        completionHandler(perform(shortcutItem))
    }

    func sceneDidBecomeActive(_ scene: UIScene) {
        BackgroundRefresh.cancel()
        model?.resume()
        Task { await AttentionNotices.askIfOwed() }
    }

    func sceneDidEnterBackground(_ scene: UIScene) {
        let running = model.map { AttentionNotice.isRunning($0.snapshot) } ?? false

        model?.suspend()
        AttentionNotices.noteLeft(chatRunning: running)

        if let model, model.connection.isPaired, !model.options.demo {
            BackgroundRefresh.schedule()
        }
    }

    private func makeRoot() -> UIViewController {
        do {
            let model = try AppModel(options: .current)

            self.model = model
            return RootViewController(model: model)
        } catch {
            CoreLog.failed("start", error)
            return LaunchFailureViewController(message: userMessage(for: error))
        }
    }

    private func open(_ context: UIOpenURLContext) {
        guard AttentionNotice.isAppScheme(context.url.scheme) else {
            return
        }

        switch context.url.host {
        case "pair": model?.receivePairLink(context.url.absoluteString)
        case "chat": openChat(context.url)
        case "new": openNewChat(NewChatPrefill(url: context.url))
        default: break
        }
    }

    @discardableResult
    private func perform(_ item: UIApplicationShortcutItem) -> Bool {
        switch item.type {
        case "local.markhor.mobile.new-chat": openNewChat(nil)
        case "local.markhor.mobile.inbox": openInbox()
        default: return false
        }

        return true
    }

    private func openInbox() {
        guard let model, model.connection.isPaired, let root = window?.rootViewController as? RootViewController else {
            return
        }

        root.showInbox()
    }

    private func openNewChat(_ prefill: NewChatPrefill?) {
        guard let model, model.connection.isPaired, let root = window?.rootViewController as? RootViewController else {
            return
        }

        root.showNewChat(prefill: prefill)
    }

    private func openChat(_ url: URL) {
        guard let model, let root = window?.rootViewController as? RootViewController,
              let target = AttentionNotice.chatTarget(
                in: url,
                serverFor: { model.fleet.serverForPairing(pairingId: $0) },
                fallback: model.servers.first?.id
              )
        else {
            return
        }

        root.openChat(serverId: target.serverId, id: target.chatId)
    }

    /* re-adding views refreshes dynamic colours */
    @objc private func themeChanged() {
        guard let window else {
            return
        }

        window.overrideUserInterfaceStyle = R4Theme.interfaceStyle
        window.subviews.forEach { view in
            view.removeFromSuperview()
            window.addSubview(view)
        }
    }
}
