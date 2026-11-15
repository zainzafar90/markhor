import UIKit

extension PageViewController {
    func askBeforeLeaving(to url: URL) {
        let alert = PageDialogs.openInSafari(host: url.host ?? "this site") {
            UIApplication.shared.open(url)
        }

        _ = presentIfFree(alert)
    }

    func presentIfFree(_ alert: UIAlertController) -> Bool {
        guard presentedViewController == nil, viewIfLoaded?.window != nil else {
            return false
        }

        present(alert, animated: true)

        return true
    }
}
