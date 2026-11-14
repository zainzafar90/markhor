import UIKit

/* three accent dots; still without motion */
final class ChatWaitMark: UIView {
    static let side: CGFloat = 14
    private let dots = (0..<3).map { _ in CALayer() }

    override init(frame: CGRect) {
        super.init(frame: frame)
        isAccessibilityElement = false

        for (index, dot) in dots.enumerated() {
            let size: CGFloat = 3.6

            dot.frame = CGRect(x: CGFloat(index) * 5, y: (Self.side - size) / 2, width: size, height: size)
            dot.cornerRadius = size / 2
            layer.addSublayer(dot)
        }

        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatWaitMark, _) in
            view.recolor()
        }
        NotificationCenter.default.addObserver(self, selector: #selector(restart), name: UIApplication.didBecomeActiveNotification, object: nil)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var intrinsicContentSize: CGSize {
        CGSize(width: Self.side, height: Self.side)
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        restart()
    }

    @objc private func restart() {
        dots.forEach { $0.removeAllAnimations() }

        guard window != nil, !UIAccessibility.isReduceMotionEnabled else {
            return
        }

        for (index, dot) in dots.enumerated() {
            let pulse = CAKeyframeAnimation(keyPath: "opacity")

            pulse.values = [0.3, 1, 0.3, 0.3]
            pulse.keyTimes = [0, 0.25, 0.5, 1]
            pulse.duration = 1.2
            pulse.repeatCount = .infinity
            pulse.timeOffset = Double(index) * 0.25
            dot.add(pulse, forKey: "pulse")
        }
    }

    private func recolor() {
        let color = UIColor.r4(\.accent).resolvedColor(with: traitCollection).cgColor

        dots.forEach { $0.backgroundColor = color }
    }
}
