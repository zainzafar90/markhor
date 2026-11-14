import UIKit

/* keeps the status bar legible over scrolled content */
final class GlassScrim: UIVisualEffectView {
    init() {
        super.init(effect: UIBlurEffect(style: .systemThinMaterial))
        isUserInteractionEnabled = false
        restyle()
        NotificationCenter.default.addObserver(
            self, selector: #selector(restyle), name: UIAccessibility.reduceTransparencyStatusDidChangeNotification, object: nil
        )
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: GlassScrim, _) in
            view.restyle()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    @objc private func restyle() {
        let blurred = GlassMetrics.usesBlur(reduceTransparency: UIAccessibility.isReduceTransparencyEnabled)

        effect = blurred ? UIBlurEffect(style: .systemThinMaterial) : nil
        backgroundColor = blurred ? nil : .r4(\.ground)
        contentView.backgroundColor = UIColor.r4(\.ground).withAlphaComponent(blurred ? 0.72 : 0)
    }
}
