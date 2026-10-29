import UIKit

final class ChatAssistantCell: UICollectionViewCell {
    private let blocks = ChatBlockStackView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        blocks.pin(to: contentView, top: 8, bottom: 8)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ rich: [RichBlock], actions: ChatRowActions) {
        blocks.onLink = actions.link
        blocks.show(rich)
        isAccessibilityElement = false
    }
}
