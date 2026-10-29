import UIKit

/* one-tap starts for the field */
final class ComposerQuickRow: UIView {
    var pick: (String) -> Void = { _ in }
    private let yes = ComposerChipButton(title: "Yes, \u{2026}")
    private let proceed = ComposerChipButton(title: "Continue")
    private var scroll: UIScrollView!

    init() {
        super.init(frame: .zero)
        scroll = ComposerChips.row([yes, proceed])
        scroll.pin(to: self, top: 0, bottom: 0, side: 0)
        yes.addAction(UIAction { [weak self] _ in self?.pick("Yes, ") }, for: .touchUpInside)
        proceed.addAction(UIAction { [weak self] _ in self?.pick("Continue") }, for: .touchUpInside)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(visible: Bool, running: Bool) {
        isHidden = !visible
        proceed.isHidden = running
    }
}
