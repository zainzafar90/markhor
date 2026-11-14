import UIKit

/* zoom and fit maths for one page */
extension ChatGalleryPage {
    var fitInsets: UIEdgeInsets {
        ChatGalleryChrome.fitInsets(safe: view.safeAreaInsets)
    }

    var fitBox: CGSize {
        ChatGalleryFit.fitBox(bounds: scroll.bounds.size, insets: fitInsets)
    }

    var actualWidthZoom: CGFloat {
        ChatGalleryFit.actualWidthZoom(fitted: picture.frame.size, in: fitBox)
    }

    var isLong: Bool {
        let scale = UIScreen.main.scale
        let points = full.map { CGSize(width: $0.natural.width / scale, height: $0.natural.height / scale) }

        return points.map { ChatGalleryFit.isLong(natural: $0, in: fitBox) } ?? false
    }

    func centre() {
        scroll.contentInset = ChatGalleryFit.contentInset(content: scroll.contentSize, bounds: scroll.bounds.size, insets: fitInsets)
    }

    @objc func toggleZoom(_ tap: UITapGestureRecognizer) {
        guard picture.image != nil else {
            return
        }

        let target = ChatGalleryFit.nextZoom(current: scroll.zoomScale, long: isLong, actualWidth: actualWidthZoom)
        let animated = !UIAccessibility.isReduceMotionEnabled

        guard target > 1 else {
            return scroll.setZoomScale(1, animated: animated)
        }

        scroll.zoom(
            to: ChatGalleryFit.zoomRect(scale: target, centre: tap.location(in: picture), box: scroll.bounds.size, content: picture.bounds.size),
            animated: animated
        )
    }
}
