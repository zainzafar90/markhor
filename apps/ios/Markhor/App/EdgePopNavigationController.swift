import UIKit

final class EdgePopNavigationController: UINavigationController, UIGestureRecognizerDelegate {
    static func canPop(depth: Int, transitioning: Bool) -> Bool {
        depth > 1 && !transitioning
    }

    /* recogniser exists only after view loads */
    override func viewDidLoad() {
        super.viewDidLoad()
        interactivePopGestureRecognizer?.delegate = self
    }

    func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
        Self.canPop(depth: viewControllers.count, transitioning: transitionCoordinator != nil)
    }
}
