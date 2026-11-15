import UIKit

/* stands alone; survives a fold */
final class ChatFileCardCell: UICollectionViewCell {
    private let column = UIStackView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        column.axis = .vertical
        column.spacing = 8
        column.alignment = .leading
        column.pin(to: contentView, top: 8, bottom: 8)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func configure(files: [FileCardFile], caption: String?, actions: ChatRowActions) {
        column.arrangedSubviews.forEach { $0.removeFromSuperview() }

        for file in files {
            let item = view(for: file, actions: actions)

            column.addArrangedSubview(item)

            if file.kind != .image {
                item.widthAnchor.constraint(equalTo: column.widthAnchor).isActive = true
            }
        }

        if let caption {
            let label = UILabel()

            label.text = caption
            label.numberOfLines = 0
            label.font = R4Font.ui(14, .regular, style: .subheadline)
            label.textColor = .r4(\.muted)
            column.addArrangedSubview(label)
        }
    }

    private func view(for file: FileCardFile, actions: ChatRowActions) -> UIView {
        if fileCardIsPage(file: file) {
            return ChatPageCardView(file: file, actions: actions)
        }

        return file.kind == .image
            ? ChatFileTileView(file: file, actions: actions)
            : ChatFileLineView(file: file, actions: actions)
    }
}
