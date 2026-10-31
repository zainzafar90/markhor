import UIKit

extension ComposerBar {
    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let base = super.hitTest(point, with: event)

        return TapArea.hit(base, at: point, in: self, among: TapArea.controls(in: self))
    }
}
