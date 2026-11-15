import UIKit

/* fades content to ground behind the floating header */
final class GlassScrim: UIView {
    enum Edge {
        case top
        case bottom
    }

    static let tail: CGFloat = 24

    private let gradient = CAGradientLayer()

    init(edge: Edge = .top) {
        super.init(frame: .zero)
        isUserInteractionEnabled = false
        transform = edge == .bottom ? CGAffineTransform(scaleX: 1, y: -1) : .identity
        layer.addSublayer(gradient)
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

    override func layoutSubviews() {
        super.layoutSubviews()
        gradient.frame = bounds
        restyle()
    }

    /* opaque to the pieces' bottom, clear one tail below */
    static func stops(height: CGFloat, solid: Bool) -> [NSNumber] {
        guard height > tail else {
            return [0, 0, 1, 1]
        }

        let edge = (height - tail) / height

        return solid ? [0, NSNumber(value: edge), NSNumber(value: edge + 0.001), 1] : [0, NSNumber(value: edge), 1, 1]
    }

    @objc private func restyle() {
        let ground = UIColor.r4(\.ground).resolvedColor(with: traitCollection)

        gradient.colors = [ground.cgColor, ground.cgColor, ground.withAlphaComponent(0).cgColor, ground.withAlphaComponent(0).cgColor]
        gradient.locations = GlassScrim.stops(height: bounds.height, solid: GlassMetrics.reducesTransparency)
    }
}
