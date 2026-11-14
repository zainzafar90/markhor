import UIKit

extension ChatTranscriptController {
    func makeJump() {
        jump.isHidden = true
        jump.alpha = 0
        jump.addAction(UIAction { [weak self] _ in self?.jumpToBottom() }, for: .touchUpInside)
        jump.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(jump)
        let bottom = jump.bottomAnchor.constraint(equalTo: view.bottomAnchor, constant: -4)

        jumpBottom = bottom
        NSLayoutConstraint.activate([jump.centerXAnchor.constraint(equalTo: view.centerXAnchor), bottom])
    }

    func setTopInset(_ inset: CGFloat) {
        guard abs(collectionView.contentInset.top - inset) > 0.5 else {
            return
        }

        collectionView.contentInset.top = inset
    }

    /* distance from the list bottom to the card top */
    func setBottomDistance(_ distance: CGFloat) {
        let inset = max(distance - view.safeAreaInsets.bottom, 0)

        guard abs(bottomDistance - distance) > 0.5 else {
            return
        }

        bottomDistance = distance
        collectionView.contentInset.bottom = inset
        jumpBottom?.constant = -(distance + 4)
    }

    func refreshJump() {
        let inset = collectionView.adjustedContentInset
        let visible = collectionView.bounds.height - inset.top - inset.bottom

        setJump(visible: ChatJumpRules.shows(distanceFromBottom: distanceFromBottom(), visibleHeight: visible))
    }

    func setJump(working: Bool) {
        jump.show(working: working)
    }

    func setJump(visible: Bool) {
        guard jump.isHidden == visible else {
            return
        }

        jump.isHidden = false

        let duration = UIAccessibility.isReduceMotionEnabled ? 0 : 0.15

        UIView.animate(withDuration: duration) {
            self.jump.alpha = visible ? 1 : 0
        } completion: { _ in
            self.jump.isHidden = !visible
        }
    }

    private func jumpToBottom() {
        following = true

        if UIAccessibility.isReduceMotionEnabled {
            scrollToBottom()
        } else {
            collectionView.setContentOffset(CGPoint(x: 0, y: bottomOffset()), animated: true)
        }
    }
}
