import UIKit

extension ChatGalleryViewController {
    func buildChrome() {
        close.setImage(LucideIcon.close.image, for: .normal)
        close.tintColor = .r4(\.text)
        close.accessibilityLabel = "Close"
        close.addAction(UIAction { [weak self] _ in self?.dismiss(animated: true) }, for: .touchUpInside)
        caption.font = R4Font.ui(13, .regular, style: .footnote)
        caption.textColor = .r4(\.muted)
        caption.lineBreakMode = .byTruncatingMiddle
        caption.isAccessibilityElement = false

        for chrome in chrome {
            chrome.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(chrome)
        }

        NSLayoutConstraint.activate([
            close.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 4),
            close.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -8),
            close.widthAnchor.constraint(equalToConstant: 44),
            close.heightAnchor.constraint(equalToConstant: 44),
            caption.centerYAnchor.constraint(equalTo: close.centerYAnchor),
            caption.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 20),
            caption.trailingAnchor.constraint(equalTo: close.leadingAnchor, constant: -8),
            pill.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            pill.bottomAnchor.constraint(equalTo: view.safeAreaLayoutGuide.bottomAnchor, constant: -12),
        ])
    }
}
