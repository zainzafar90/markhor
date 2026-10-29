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

        let window = UIWindow(windowScene: windowScene)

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
        model?.resume()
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
        model?.suspend()
    }

    private var isCoverable: Bool {
        let root = window?.rootViewController as? RootViewController

        return root?.presentedViewController != nil || (root?.viewControllers.count ?? 0) > 1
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
        guard context.url.scheme == "zenro" else {
            return
        }

        switch context.url.host {
        case "pair": model?.receivePairLink(context.url.absoluteString)
        case "chat": openChat(context.url)
        default: break
        }
    }

    private func openChat(_ url: URL) {
        guard let id = url.pathComponents.dropFirst().first, let root = window?.rootViewController as? RootViewController else {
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
