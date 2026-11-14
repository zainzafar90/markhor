import UIKit

/* flat count; VoiceOver hears it through the page label instead */
final class ChatGalleryPill: UIView {
    private let label = UILabel()

    override init(frame: CGRect) {
        super.init(frame: frame)
        isAccessibilityElement = false
        label.font = R4Font.mono(13, .regular, style: .footnote)
        label.adjustsFontForContentSizeCategory = true
        label.textColor = .r4(\.text)
        label.translatesAutoresizingMaskIntoConstraints = false
        addSubview(label)
        NSLayoutConstraint.activate([
            heightAnchor.constraint(equalToConstant: ChatGalleryChrome.height),
            label.centerYAnchor.constraint(equalTo: centerYAnchor),
            label.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 14),
            label.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -14),
        ])
        ChatGalleryChrome.style(self)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(index: Int, count: Int) {
        isHidden = count < 2
        label.text = ChatGalleryCount.text(index: index, count: count)
    }
}
