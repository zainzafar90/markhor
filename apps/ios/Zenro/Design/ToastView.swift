/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

/* one flat line that fades in, waits, fades out */
final class ToastView: UILabel {
    static func show(_ message: String, in host: UIView) {
        let toast = ToastView()
        toast.text = message
        toast.numberOfLines = 2
        toast.textAlignment = .center
        toast.font = R4Font.ui(14, .medium, style: .subheadline)
        toast.textColor = .r4(\.text)
        toast.backgroundColor = .r4(\.raised)
        toast.layer.borderWidth = 1 / UIScreen.main.scale
        toast.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: host.traitCollection).cgColor
        toast.layer.cornerRadius = R4Theme.radii.chip
        toast.layer.masksToBounds = true
        toast.alpha = 0
        toast.translatesAutoresizingMaskIntoConstraints = false
        host.addSubview(toast)

        NSLayoutConstraint.activate([
            toast.centerXAnchor.constraint(equalTo: host.centerXAnchor),
            toast.bottomAnchor.constraint(equalTo: host.safeAreaLayoutGuide.bottomAnchor, constant: -16),
            toast.leadingAnchor.constraint(greaterThanOrEqualTo: host.leadingAnchor, constant: 24),
            toast.trailingAnchor.constraint(lessThanOrEqualTo: host.trailingAnchor, constant: -24),
        ])
        toast.fade(to: 1, delay: 0) {
            toast.fade(to: 0, delay: 2.4) { toast.removeFromSuperview() }
        }
    }

    override func drawText(in rect: CGRect) {
        super.drawText(in: rect.inset(by: UIEdgeInsets(top: 10, left: 14, bottom: 10, right: 14)))
    }

    override var intrinsicContentSize: CGSize {
        let size = super.intrinsicContentSize
        return CGSize(width: size.width + 28, height: size.height + 20)
    }

    private func fade(to alpha: CGFloat, delay: TimeInterval, done: @escaping () -> Void) {
        UIView.animate(withDuration: 0.15, delay: delay, options: .curveLinear) {
            self.alpha = alpha
        } completion: { _ in
            done()
        }
    }
}
