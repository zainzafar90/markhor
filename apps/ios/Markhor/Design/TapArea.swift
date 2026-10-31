import UIKit

/* small targets answer touches up to 44pt wide and high */
enum TapArea {
    static let minimum: CGFloat = 44

    static func widened(_ rect: CGRect) -> CGRect {
        let across = max(0, (minimum - rect.width) / 2)
        let down = max(0, (minimum - rect.height) / 2)

        return rect.insetBy(dx: -across, dy: -down)
    }

    static func controls(in host: UIView) -> [UIControl] {
        host.subviews.flatMap { view -> [UIControl] in
            guard !view.isHidden, view.alpha > 0.01, view.isUserInteractionEnabled else {
                return []
            }

            if let control = view as? UIControl {
                return [control]
            }

            return controls(in: view)
        }
    }

    static func hit(_ base: UIView?, at point: CGPoint, in host: UIView, among targets: [UIView]) -> UIView? {
        guard let base else {
            return nil
        }

        if targets.contains(where: { base.isDescendant(of: $0) }) {
            return base
        }

        return nearest(to: point, in: host, among: targets) ?? base
    }

    private static func nearest(to point: CGPoint, in host: UIView, among targets: [UIView]) -> UIView? {
        let reached = targets.map { (view: $0, frame: host.convert($0.bounds, from: $0)) }
            .filter { widened($0.frame).contains(point) }

        return reached.min { gap(point, $0.frame) < gap(point, $1.frame) }?.view
    }

    private static func gap(_ point: CGPoint, _ frame: CGRect) -> CGFloat {
        hypot(point.x - frame.midX, point.y - frame.midY)
    }
}
