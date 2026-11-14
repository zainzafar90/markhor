import UIKit

/* sized by count alone: no layout shift */
final class ChatImageGridView: UIView {
    private var plan = ChatImageGridPlan.empty
    private var thumbs: [ChatAttachmentThumb] = []
    private var count = 0
    private var available: CGFloat = 0

    override var intrinsicContentSize: CGSize {
        plan.size
    }

    func show(_ images: [AttachmentView], actions: ChatRowActions, available: CGFloat) {
        thumbs.forEach { $0.removeFromSuperview() }
        count = images.count
        self.available = available
        plan = ChatImageGridLayout.plan(count: count, width: available)
        isHidden = images.isEmpty
        thumbs = zip(images, plan.cells).map { file, cell in
            ChatAttachmentThumb(file: file, actions: actions, hidden: cell.hidden)
        }
        thumbs.forEach(addSubview)
        place()
        invalidateIntrinsicContentSize()
    }

    func resize(available next: CGFloat) {
        guard next != available else {
            return
        }

        available = next
        plan = ChatImageGridLayout.plan(count: count, width: next)
        place()
        invalidateIntrinsicContentSize()
    }

    private func place() {
        let radius = R4Theme.radii.card

        for (thumb, cell) in zip(thumbs, plan.cells) {
            thumb.frame = cell.frame
            thumb.round(outline: cell.corners, radius: radius)
        }
    }
}
