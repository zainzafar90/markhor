import UIKit

/* arrow keys, Reduce Motion swipes, swipe down to dismiss */
extension ChatGalleryViewController: UIGestureRecognizerDelegate {
    private static let dismissDistance: CGFloat = 140
    private static let dismissSpeed: CGFloat = 900

    override var keyCommands: [UIKeyCommand]? {
        guard items.count > 1 else {
            return []
        }

        return [
            command(UIKeyCommand.inputLeftArrow, #selector(showPrevious)),
            command(UIKeyCommand.inputRightArrow, #selector(showNext)),
        ]
    }

    func buildInput() {
        let drag = UIPanGestureRecognizer(target: self, action: #selector(dragDown))

        drag.delegate = self
        view.addGestureRecognizer(drag)

        swipes = [UISwipeGestureRecognizer.Direction.left, .right].map { direction in
            let swipe = UISwipeGestureRecognizer(target: self, action: #selector(swiped))

            swipe.direction = direction
            view.addGestureRecognizer(swipe)

            return swipe
        }
        NotificationCenter.default.addObserver(
            self, selector: #selector(motionChanged), name: UIAccessibility.reduceMotionStatusDidChangeNotification, object: nil
        )
    }

    func gestureRecognizerShouldBegin(_ gesture: UIGestureRecognizer) -> Bool {
        guard let drag = gesture as? UIPanGestureRecognizer else {
            return true
        }

        let speed = drag.velocity(in: view)

        return currentIsAtFit && speed.y > 0 && speed.y > 1.5 * abs(speed.x)
    }

    func gestureRecognizer(_ gesture: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer) -> Bool {
        true
    }

    private func command(_ input: String, _ action: Selector) -> UIKeyCommand {
        let command = UIKeyCommand(input: input, modifierFlags: [], action: action)

        command.wantsPriorityOverSystemBehavior = true

        return command
    }

    @objc private func showPrevious() {
        move(by: -1)
    }

    @objc private func showNext() {
        move(by: 1)
    }

    @objc private func swiped(_ swipe: UISwipeGestureRecognizer) {
        move(by: swipe.direction == .left ? 1 : -1)
    }

    @objc private func motionChanged() {
        updatePaging()
    }

    @objc private func dragDown(_ drag: UIPanGestureRecognizer) {
        let distance = max(0, drag.translation(in: view).y)

        switch drag.state {
        case .changed:
            follow(distance)
        case .ended:
            let flung = drag.velocity(in: view).y > Self.dismissSpeed

            if distance > Self.dismissDistance || flung {
                finishDismiss()
            } else {
                follow(0, animated: true)
            }
        case .cancelled, .failed:
            follow(0, animated: true)
        default:
            break
        }
    }

    private func follow(_ distance: CGFloat, animated: Bool = false) {
        let apply = {
            self.pager.view.transform = CGAffineTransform(translationX: 0, y: distance)
            self.chrome.forEach { $0.alpha = 1 - min(1, distance / 300) }
        }

        if animated {
            UIView.animate(withDuration: 0.2, animations: apply)
        } else {
            apply()
        }
    }

    private func finishDismiss() {
        guard !UIAccessibility.isReduceMotionEnabled else {
            return dismiss(animated: false)
        }

        UIView.animate(withDuration: 0.2) {
            self.pager.view.transform = CGAffineTransform(translationX: 0, y: self.view.bounds.height)
            self.chrome.forEach { $0.alpha = 0 }
        } completion: { _ in
            self.dismiss(animated: false)
        }
    }
}
