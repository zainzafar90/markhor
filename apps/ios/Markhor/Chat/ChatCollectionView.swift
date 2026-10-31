import UIKit

/* reports each layout pass so the tail can stay pinned while rows resize */
final class ChatCollectionView: UICollectionView {
    var didLayout: () -> Void = {}

    override func layoutSubviews() {
        super.layoutSubviews()
        didLayout()
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let base = super.hitTest(point, with: event)
        let tappable = visibleCells.filter { $0 is ChatReasoningCell || (($0 as? ChatMarkerCell)?.forks ?? false) }

        return TapArea.hit(base, at: point, in: self, among: TapArea.controls(in: self) + tappable)
    }
}
