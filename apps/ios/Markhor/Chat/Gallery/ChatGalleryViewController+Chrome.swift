import UIKit

extension ChatGalleryViewController {
    func buildChrome() {
        close.addAction(UIAction { [weak self] _ in self?.dismiss(animated: true) }, for: .touchUpInside)

        for chrome in chrome {
            chrome.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(chrome)
        }

        let safe = view.safeAreaLayoutGuide

        NSLayoutConstraint.activate([
            close.topAnchor.constraint(equalTo: safe.topAnchor, constant: ChatGalleryChrome.gap),
            close.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -16),
            caption.centerYAnchor.constraint(equalTo: close.centerYAnchor),
            caption.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 16),
            caption.trailingAnchor.constraint(lessThanOrEqualTo: close.leadingAnchor, constant: -ChatGalleryChrome.gap),
            pill.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            pill.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -ChatGalleryChrome.bottomGap),
        ])
    }
}
