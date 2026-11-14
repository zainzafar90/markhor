import UIKit

/* sizes are points unless named pixels */
enum ChatGalleryFit {
    static let maxZoom: CGFloat = 4
    static let tapZoom: CGFloat = 2
    /* under half size is hard to read */
    static let longBelow: CGFloat = 0.5
    static let fitTolerance: CGFloat = 1.01

    static func fitted(_ image: CGSize, in box: CGSize) -> CGSize {
        guard image.width > 0, image.height > 0, box.width > 0, box.height > 0 else {
            return .zero
        }

        let scale = min(box.width / image.width, box.height / image.height)

        return CGSize(width: image.width * scale, height: image.height * scale)
    }

    /* where a picture at fit scale may sit */
    static func fitBox(bounds: CGSize, insets: UIEdgeInsets) -> CGSize {
        CGSize(
            width: max(bounds.width - insets.left - insets.right, 0),
            height: max(bounds.height - insets.top - insets.bottom, 0)
        )
    }

    /* centred in fit box; bigger scrolls under bars */
    static func contentInset(content: CGSize, bounds: CGSize, insets: UIEdgeInsets) -> UIEdgeInsets {
        let box = fitBox(bounds: bounds, insets: insets)
        let x = max(0, (box.width - content.width) / 2)
        let y = max(0, (box.height - content.height) / 2)

        return UIEdgeInsets(top: insets.top + y, left: insets.left + x, bottom: insets.bottom + y, right: insets.right + x)
    }

    static func isLong(natural: CGSize, in box: CGSize) -> Bool {
        guard natural.width > 0, natural.height > 0 else {
            return false
        }

        return min(box.width / natural.width, box.height / natural.height) < longBelow
    }

    /* zoom that makes the picture as wide as the box */
    static func actualWidthZoom(fitted: CGSize, in box: CGSize) -> CGFloat {
        guard fitted.width > 0 else {
            return 1
        }

        return max(1, box.width / fitted.width)
    }

    static func isAtFit(_ zoom: CGFloat) -> Bool {
        zoom <= fitTolerance
    }

    static func nextZoom(current: CGFloat, long: Bool, actualWidth: CGFloat) -> CGFloat {
        if !isAtFit(current) {
            return 1
        }

        return long && actualWidth > fitTolerance ? actualWidth : tapZoom
    }

    /* visible rect in picture space, kept inside the picture */
    static func zoomRect(scale: CGFloat, centre: CGPoint, box: CGSize, content: CGSize) -> CGRect {
        let size = CGSize(width: box.width / scale, height: box.height / scale)
        let x = min(max(centre.x - size.width / 2, 0), max(content.width - size.width, 0))
        let y = min(max(centre.y - size.height / 2, 0), max(content.height - size.height, 0))

        return CGRect(origin: CGPoint(x: x, y: y), size: size)
    }
}

enum ChatGalleryCount {
    static func text(index: Int, count: Int) -> String {
        "\(index + 1) / \(count)"
    }

    static func label(name: String, index: Int, count: Int) -> String {
        count > 1 ? "\(name), image \(index + 1) of \(count)" : name
    }

    static func announcement(index: Int, count: Int) -> String {
        "image \(index + 1) of \(count)"
    }

    /* clamped: no wrap at the ends */
    static func stepped(_ index: Int, by step: Int, count: Int) -> Int {
        min(max(index + step, 0), count - 1)
    }

    /* full-size pictures stay only for the page and one either side */
    static func keepsFull(_ index: Int, current: Int) -> Bool {
        abs(index - current) <= 1
    }
}
