import UIKit

/* context window used, as a ring and a number */
final class ChatContextRing: UIView {
    private let track = CAShapeLayer()
    private let arc = CAShapeLayer()
    private let label = UILabel()

    init() {
        super.init(frame: .zero)
        for shape in [track, arc] {
            shape.fillColor = nil
            shape.lineWidth = 2
            layer.addSublayer(shape)
        }

        arc.lineCap = .round
        arc.transform = CATransform3DMakeRotation(-.pi / 2, 0, 0, 1)
        label.font = R4Font.mono(11, .regular, style: .caption2)

        let row = UIStackView(arrangedSubviews: [UIView(), label])

        row.spacing = 4
        row.alignment = .center
        row.pin(to: self, top: 0, bottom: 0, side: 0)
        row.arrangedSubviews[0].widthAnchor.constraint(equalToConstant: 16).isActive = true
        row.arrangedSubviews[0].heightAnchor.constraint(equalToConstant: 16).isActive = true
        isAccessibilityElement = true
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatContextRing, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func layoutSubviews() {
        super.layoutSubviews()

        let frame = CGRect(x: 0, y: (bounds.height - 16) / 2, width: 16, height: 16)
        let path = UIBezierPath(ovalIn: CGRect(x: 0, y: 0, width: 16, height: 16).insetBy(dx: 1.5, dy: 1.5)).cgPath

        for shape in [track, arc] {
            shape.bounds = CGRect(x: 0, y: 0, width: 16, height: 16)
            shape.position = CGPoint(x: frame.midX, y: frame.midY)
            shape.path = path
        }

        recolor()
    }

    func show(percent: UInt8?) {
        isHidden = percent == nil

        guard let percent else {
            return
        }

        label.text = "\(percent)%"
        arc.strokeEnd = CGFloat(min(percent, 100)) / 100
        accessibilityLabel = "Context \(percent) percent used"
        recolor()
    }

    private func recolor() {
        let high = (arc.strokeEnd) > 0.85

        track.strokeColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        arc.strokeColor = (high ? UIColor.r4(\.needsYou) : .r4(\.muted)).resolvedColor(with: traitCollection).cgColor
        label.textColor = .r4(\.faint)
    }
}
