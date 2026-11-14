import UIKit

final class StatusRingView: UIView {
    private let box = CALayer()
    private var status: CardStatus = .idle
    private var progress: Double?
    private var shelved = false
    private var side: CGFloat

    /* drawn at 16, scaled; strokes fixed */
    private var scale: CGFloat { side / 16 }
    private var ringRadius: CGFloat { (side - (side >= 16 ? 2 : 0) - 1.5) / 2 }

    init(diameter: CGFloat = 16) {
        side = diameter
        super.init(frame: CGRect(x: 0, y: 0, width: diameter, height: diameter))
        layer.addSublayer(box)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: StatusRingView, _) in
            view.rebuild()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var intrinsicContentSize: CGSize {
        CGSize(width: side, height: side)
    }

    func setDiameter(_ diameter: CGFloat) {
        guard diameter != side else {
            return
        }

        side = diameter
        invalidateIntrinsicContentSize()
        rebuild()
    }

    func configure(status: CardStatus, steps: (done: UInt32, total: UInt32), shelved: Bool) {
        self.status = status
        self.shelved = shelved
        progress = steps.total == 0 ? nil : min(max(Double(steps.done) / Double(steps.total), 0), 1)
        rebuild()
    }

    private func rebuild() {
        box.sublayers?.forEach { $0.removeFromSuperlayer() }
        box.frame = CGRect(x: 0, y: 0, width: side, height: side)

        if shelved {
            box.addSublayer(circle(radius: ringRadius, color: faint, width: 1.8, dash: [0.1, 3], round: true))
            return
        }

        switch status {
        case .working: addWorking()
        case .needsYou: addNeedsYou()
        case .done: addSolid(.r4(\.done), glyph: side < 12 ? [] : [[(5, 8.3), (7, 10.3), (11, 5.9)]])
        case .failed: addSolid(.r4(\.failed), glyph: [[(5.6, 5.6), (10.4, 10.4)], [(10.4, 5.6), (5.6, 10.4)]])
        case .stopped: addSolid(.r4(\.faint), glyph: [[(5.2, 8), (10.8, 8)]])
        case .queued, .idle: box.addSublayer(circle(radius: ringRadius, color: faint, width: 1.5))
        }
    }

    private var faint: UIColor {
        .r4(\.faint)
    }

    private func addWorking() {
        let blue = UIColor.r4(\.working)

        guard let progress else {
            let spinner = circle(radius: ringRadius, color: blue, width: 1.5, dash: [NSNumber(value: 3 * scale), NSNumber(value: 2.6 * scale)])
            box.addSublayer(spinner)
            spin(spinner)
            return
        }

        box.addSublayer(circle(radius: ringRadius, color: blue, width: 1.5))

        let pie = circle(radius: 2.5 * scale, color: blue, width: 5 * scale)
        pie.transform = CATransform3DMakeRotation(-.pi / 2, 0, 0, 1)
        pie.strokeEnd = CGFloat(progress)
        box.addSublayer(pie)
    }

    private func addNeedsYou() {
        let amber = UIColor.r4(\.needsYou)
        let dot = circle(radius: 2.6 * scale, color: amber, width: 0)

        dot.fillColor = resolved(amber)
        box.addSublayer(circle(radius: ringRadius, color: amber, width: 1.5))
        box.addSublayer(dot)
    }

    private func addSolid(_ color: UIColor, glyph: [[(CGFloat, CGFloat)]]) {
        let disc = circle(radius: side / 2 - (side >= 16 ? 1 : 0), color: color, width: 0)

        disc.fillColor = resolved(color)
        box.addSublayer(disc)

        guard !glyph.isEmpty else {
            return
        }

        let cut = CAShapeLayer()
        cut.path = glyphPath(glyph)
        cut.strokeColor = resolved(.r4(\.card))
        cut.fillColor = nil
        cut.lineWidth = 1.6 * scale
        cut.lineCap = .round
        box.addSublayer(cut)
    }

    private func glyphPath(_ lines: [[(CGFloat, CGFloat)]]) -> CGPath {
        let path = UIBezierPath()

        for line in lines {
            path.move(to: CGPoint(x: line[0].0 * scale, y: line[0].1 * scale))
            line.dropFirst().forEach { path.addLine(to: CGPoint(x: $0.0 * scale, y: $0.1 * scale)) }
        }

        return path.cgPath
    }

    private func circle(radius: CGFloat, color: UIColor, width: CGFloat, dash: [NSNumber]? = nil, round: Bool = false) -> CAShapeLayer {
        let shape = CAShapeLayer()
        shape.frame = CGRect(x: 0, y: 0, width: side, height: side)
        shape.path = UIBezierPath(arcCenter: CGPoint(x: side / 2, y: side / 2), radius: radius, startAngle: 0, endAngle: .pi * 2, clockwise: true).cgPath
        shape.fillColor = nil
        shape.strokeColor = resolved(color)
        shape.lineWidth = width
        shape.lineDashPattern = dash
        shape.lineCap = round ? .round : .butt
        return shape
    }

    private func spin(_ layer: CAShapeLayer) {
        guard !UIAccessibility.isReduceMotionEnabled else {
            return
        }

        let turn = CABasicAnimation(keyPath: "transform.rotation.z")
        turn.fromValue = 0
        turn.toValue = Double.pi * 2
        turn.duration = 6
        turn.repeatCount = .infinity
        layer.add(turn, forKey: "turn")
    }

    private func resolved(_ color: UIColor) -> CGColor {
        color.resolvedColor(with: traitCollection).cgColor
    }
}
