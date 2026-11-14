import UIKit

enum ChatImageGridCorners {
    static let inner: CGFloat = 3

    /* outline takes token radius; inner small */
    static func path(in rect: CGRect, outline: UIRectCorner, radius: CGFloat) -> CGPath {
        let cap = min(rect.width, rect.height) / 2

        func size(_ corner: UIRectCorner) -> CGFloat {
            min(outline.contains(corner) ? radius : inner, cap)
        }

        let tl = size(.topLeft)
        let tr = size(.topRight)
        let br = size(.bottomRight)
        let bl = size(.bottomLeft)
        let path = UIBezierPath()

        path.move(to: CGPoint(x: rect.minX + tl, y: rect.minY))
        path.addLine(to: CGPoint(x: rect.maxX - tr, y: rect.minY))
        path.addArc(withCenter: CGPoint(x: rect.maxX - tr, y: rect.minY + tr), radius: tr, startAngle: -.pi / 2, endAngle: 0, clockwise: true)
        path.addLine(to: CGPoint(x: rect.maxX, y: rect.maxY - br))
        path.addArc(withCenter: CGPoint(x: rect.maxX - br, y: rect.maxY - br), radius: br, startAngle: 0, endAngle: .pi / 2, clockwise: true)
        path.addLine(to: CGPoint(x: rect.minX + bl, y: rect.maxY))
        path.addArc(withCenter: CGPoint(x: rect.minX + bl, y: rect.maxY - bl), radius: bl, startAngle: .pi / 2, endAngle: .pi, clockwise: true)
        path.addLine(to: CGPoint(x: rect.minX, y: rect.minY + tl))
        path.addArc(withCenter: CGPoint(x: rect.minX + tl, y: rect.minY + tl), radius: tl, startAngle: .pi, endAngle: 1.5 * .pi, clockwise: true)
        path.close()

        return path.cgPath
    }
}
