import UIKit

/* files named with @ in the draft; tap drops one */
final class ComposerMentionStrip: UIView {
    var remove: (String) -> Void = { _ in }
    private var shown: [MentionChip] = []
    private var scroll: UIScrollView?

    init() {
        super.init(frame: .zero)
        isHidden = true
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(text: String) {
        let next = mentionChips(text: text)

        guard next != shown else {
            return
        }

        shown = next
        scroll?.removeFromSuperview()
        isHidden = next.isEmpty

        let buttons = next.map(button)
        let row = ComposerChips.row(buttons)

        row.pin(to: self, top: 0, bottom: 0, side: 0)
        scroll = row
    }

    private func button(_ chip: MentionChip) -> UIView {
        let title = chip.folder ? "\(chip.name)/  \u{2715}" : "\(chip.name)  \u{2715}"
        let button = ComposerChipButton(title: title)

        button.accessibilityLabel = "Remove mention of \(chip.path)"
        button.addAction(UIAction { [weak self] _ in self?.remove(chip.path) }, for: .touchUpInside)
        return button
    }
}
