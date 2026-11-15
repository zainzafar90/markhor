import UIKit

/* chrome on top; the status covers only the page */
enum PageLayout {
    static func pin(chrome: UIView, page: UIView, status: UIView, in view: UIView) {
        for each in [page, status, chrome] {
            each.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(each)
        }

        NSLayoutConstraint.activate([
            chrome.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            chrome.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            chrome.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            page.topAnchor.constraint(equalTo: chrome.bottomAnchor),
            page.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            page.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            page.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            status.topAnchor.constraint(equalTo: page.topAnchor),
            status.leadingAnchor.constraint(equalTo: page.leadingAnchor),
            status.trailingAnchor.constraint(equalTo: page.trailingAnchor),
            status.bottomAnchor.constraint(equalTo: page.bottomAnchor),
        ])
    }
}
