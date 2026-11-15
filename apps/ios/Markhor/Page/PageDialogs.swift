import UIKit

/* titled with the file name so a page cannot pose as Markhor */
enum PageDialogs {
    static func alert(title: String, message: String, done: @escaping () -> Void) -> UIAlertController {
        let alert = UIAlertController(title: title, message: message, preferredStyle: .alert)

        alert.addAction(UIAlertAction(title: "OK", style: .default) { _ in done() })

        return alert
    }

    static func confirm(title: String, message: String, done: @escaping (Bool) -> Void) -> UIAlertController {
        let alert = UIAlertController(title: title, message: message, preferredStyle: .alert)

        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel) { _ in done(false) })
        alert.addAction(UIAlertAction(title: "OK", style: .default) { _ in done(true) })

        return alert
    }

    static func prompt(title: String, message: String, initial: String?, done: @escaping (String?) -> Void) -> UIAlertController {
        let alert = UIAlertController(title: title, message: message, preferredStyle: .alert)

        alert.addTextField { $0.text = initial }
        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel) { _ in done(nil) })
        alert.addAction(UIAlertAction(title: "OK", style: .default) { [weak alert] _ in done(alert?.textFields?.first?.text) })

        return alert
    }

    static func openInSafari(host: String, yes: @escaping () -> Void) -> UIAlertController {
        let alert = UIAlertController(title: "Open \(host) in Safari?", message: nil, preferredStyle: .alert)

        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: "Open", style: .default) { _ in yes() })

        return alert
    }
}
