import UIKit

extension ChatTranscriptController {
    /* a hidden row is left alone */
    func reveal(_ key: String) {
        guard let path = dataSource.indexPath(for: key) else {
            return
        }

        following = false
        collectionView.scrollToItem(at: path, at: .centeredVertically, animated: !UIAccessibility.isReduceMotionEnabled)
        refreshJump()
    }
}
