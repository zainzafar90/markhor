/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var model: AppModel?
    private var cover: UIView?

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
        NotificationCenter.default.addObserver(
            self, selector: #selector(themeChanged), name: R4Theme.didChange, object: nil
        )
    }

    func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) {
        contexts.forEach(open)
    }

    func sceneDidBecomeActive(_ scene: UIScene) {
        cover?.removeFromSuperview()
        cover = nil
        BackgroundRefresh.cancel()
        model?.resume()
        Task { await AttentionNotices.askIfOwed() }
    }

    func sceneWillResignActive(_ scene: UIScene) {
        guard isCoverable else {
            return
        }

        let shade = UIView(frame: window?.bounds ?? .zero)
        shade.backgroundColor = .r4(\.ground)
        shade.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        window?.addSubview(shade)
        cover = shade
    }

    func sceneDidEnterBackground(_ scene: UIScene) {
        let running = model.map { AttentionNotice.isRunning($0.snapshot) } ?? false

        model?.suspend()
        AttentionNotices.noteLeft(chatRunning: running)

        if let model, model.connection.isPaired, !model.options.demo {
            BackgroundRefresh.schedule()
        }
    }

    private var isCoverable: Bool {
        let root = window?.rootViewController as? RootViewController

        return root?.presentedViewController != nil || root?.openChatId != nil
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
        default: break
        }
    }

    private func openChat(_ url: URL) {
        guard let model, let root = window?.rootViewController as? RootViewController,
              let id = AttentionNotice.chatId(in: url, current: model.client.pairingId())
        else {
            return
        }

        root.openChat(id: id)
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
