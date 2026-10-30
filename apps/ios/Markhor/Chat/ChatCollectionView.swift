import UIKit

/* reports each layout pass so the tail can stay pinned while rows resize */
final class ChatCollectionView: UICollectionView {
    var didLayout: () -> Void = {}

    override func layoutSubviews() {
        super.layoutSubviews()
        didLayout()
    }
}
