import UIKit

final class ChatAssistantCell: UICollectionViewCell {
    private let blocks = ChatBlockStackView()
    private let replyActions = ChatReplyActionsView()

    override init(frame: CGRect) {
        super.init(frame: frame)

        let column = UIStackView(arrangedSubviews: [blocks, replyActions])

        column.axis = .vertical
        column.alignment = .leading
        replyActions.transform = CGAffineTransform(translationX: -(ChatReplyActionsView.side - ChatReplyActionsView.icon) / 2, y: 0)
        blocks.widthAnchor.constraint(equalTo: column.widthAnchor).isActive = true
        column.pin(to: contentView, top: 8, bottom: 8)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(_ row: ChatRow, showsActions: Bool, actions: ChatRowActions) {
        guard case .assistant(let rich, _) = row.body else {
            return
        }

        blocks.onLink = actions.link
        blocks.show(rich)
        replyActions.isHidden = !showsActions
        replyActions.show(key: row.key, body: row.body)
        isAccessibilityElement = false
    }
}
