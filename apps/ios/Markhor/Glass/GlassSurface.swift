import UIKit

/* blur, hairline, continuous corners; solid when transparency is off */
final class GlassSurface: UIView {
    enum Shape {
        case capsule
        case rounded(CGFloat)
    }

    let content: UIView
    private let blur = UIVisualEffectView(effect: UIBlurEffect(style: .systemThinMaterial))
    private let shape: Shape

    init(_ shape: Shape) {
        self.shape = shape
        content = blur.contentView
        super.init(frame: .zero)
        clipsToBounds = true
        layer.cornerCurve = .continuous
        layer.borderWidth = 1 / UIScreen.main.scale
        blur.frame = bounds
        blur.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        addSubview(blur)
        restyle()
        NotificationCenter.default.addObserver(
            self, selector: #selector(restyle), name: UIAccessibility.reduceTransparencyStatusDidChangeNotification, object: nil
        )
        registerForTraitChanges([UITraitUserInterfaceStyle.self, UITraitAccessibilityContrast.self]) { (view: GlassSurface, _) in
            view.restyle()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func layoutSubviews() {
        super.layoutSubviews()

        switch shape {
        case .capsule: layer.cornerRadius = bounds.height / 2
        case .rounded(let radius): layer.cornerRadius = radius
        }
    }

    @objc private func restyle() {
        let blurred = GlassMetrics.usesBlur(reduceTransparency: GlassMetrics.reducesTransparency)
        let alpha = GlassMetrics.lineAlpha(highContrast: traitCollection.accessibilityContrast == .high)

        blur.effect = blurred ? UIBlurEffect(style: .systemThinMaterial) : nil
        blur.backgroundColor = blurred ? nil : .r4(\.raised)
        let tint = UIColor.r4(traitCollection.userInterfaceStyle == .light ? \.card : \.raised)
        content.backgroundColor = blurred ? tint.withAlphaComponent(GlassMetrics.tintAlpha) : .clear
        layer.borderColor = UIColor.r4(\.line).withAlphaComponent(alpha).resolvedColor(with: traitCollection).cgColor
    }
}
