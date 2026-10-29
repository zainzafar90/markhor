import UIKit

extension UIView {
    /* pins a view to a cell's content with row padding */
    func pin(to host: UIView, top: CGFloat = 6, bottom: CGFloat = 6, side: CGFloat = 16) {
        translatesAutoresizingMaskIntoConstraints = false
        host.addSubview(self)
        NSLayoutConstraint.activate([
            topAnchor.constraint(equalTo: host.topAnchor, constant: top),
            bottomAnchor.constraint(equalTo: host.bottomAnchor, constant: -bottom),
            leadingAnchor.constraint(equalTo: host.leadingAnchor, constant: side),
            trailingAnchor.constraint(equalTo: host.trailingAnchor, constant: -side),
        ])
    }
}
