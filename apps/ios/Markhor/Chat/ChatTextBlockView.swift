import UIKit

/* links resolve by tap; long-press stays for Copy */
final class ChatTextBlockView: UITextView {
    var onLink: ((URL) -> Void)?
    private var shown: NSAttributedString?

    /* TextKit 1 stack so the layout manager can draw chips */
    init() {
        let storage = NSTextStorage()
        let manager = ChatChipLayoutManager()
        let container = NSTextContainer(size: CGSize(width: 0, height: CGFloat.greatestFiniteMagnitude))

        container.widthTracksTextView = true
        storage.addLayoutManager(manager)
        manager.addTextContainer(container)
        super.init(frame: .zero, textContainer: container)
        isEditable = false
        isSelectable = false
        isScrollEnabled = false
        backgroundColor = .clear
        textContainerInset = .zero
        textContainer.lineFragmentPadding = 0
        adjustsFontForContentSizeCategory = true
        linkTextAttributes = [.foregroundColor: UIColor.r4(\.accent), .underlineStyle: NSUnderlineStyle.single.rawValue]
        addGestureRecognizer(UITapGestureRecognizer(target: self, action: #selector(tapped(_:))))
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ text: NSAttributedString) {
        guard shown?.isEqual(to: text) != true else {
            return
        }

        shown = text
        attributedText = text
        invalidateIntrinsicContentSize()
    }

    @objc private func tapped(_ gesture: UITapGestureRecognizer) {
        guard let link = link(at: gesture.location(in: self)) else {
            return
        }

        onLink?(link)
    }

    private func link(at point: CGPoint) -> URL? {
        guard let position = closestPosition(to: point), textStorage.length > 0 else {
            return nil
        }

        let offset = min(self.offset(from: beginningOfDocument, to: position), textStorage.length - 1)
        var range = NSRange(location: 0, length: 0)

        return textStorage.attribute(.link, at: max(offset, 0), effectiveRange: &range) as? URL
    }
}
