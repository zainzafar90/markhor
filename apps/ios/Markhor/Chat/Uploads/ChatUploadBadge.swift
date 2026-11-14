import UIKit

/* quiet upload mark over an image; flat, no shadow */
final class ChatUploadBadge: UIView {
    private let track = CAShapeLayer()
    private let arc = CAShapeLayer()
    private let spinner = UIActivityIndicatorView(style: .medium)
    private let retry = UILabel()
    private var shown = UploadPhase.ready

    override init(frame: CGRect) {
        super.init(frame: frame)
        isUserInteractionEnabled = false
        track.fillColor = nil
        arc.fillColor = nil
        arc.lineCap = .round
        layer.addSublayer(track)
        layer.addSublayer(arc)
        spinner.hidesWhenStopped = true
        spinner.translatesAutoresizingMaskIntoConstraints = false
        addSubview(spinner)
        retry.text = "Retry"
        retry.font = R4Font.ui(12, .medium, style: .caption1)
        retry.translatesAutoresizingMaskIntoConstraints = false
        addSubview(retry)
        NSLayoutConstraint.activate([
            spinner.centerXAnchor.constraint(equalTo: centerXAnchor),
            spinner.centerYAnchor.constraint(equalTo: centerYAnchor),
            retry.centerXAnchor.constraint(equalTo: centerXAnchor),
            retry.centerYAnchor.constraint(equalTo: centerYAnchor),
        ])
        applyTheme()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatUploadBadge, _) in
            view.applyTheme()
        }
        show(.ready)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func layoutSubviews() {
        super.layoutSubviews()

        let radius = ChatUploadBadgeRules.ringRadius(side: min(bounds.width, bounds.height))
        let path = UIBezierPath(
            arcCenter: CGPoint(x: bounds.midX, y: bounds.midY), radius: radius,
            startAngle: -.pi / 2, endAngle: 1.5 * .pi, clockwise: true
        ).cgPath

        retry.isHidden = ChatUploadBadgeRules.mode(shown) != .retry || bounds.width < 48
        track.path = path
        arc.path = path
        track.lineWidth = ChatUploadBadgeRules.lineWidth
        arc.lineWidth = ChatUploadBadgeRules.lineWidth
    }

    func show(_ phase: UploadPhase) {
        shown = phase

        let mode = ChatUploadBadgeRules.mode(phase)

        isHidden = mode == .none
        backgroundColor = mode == .none ? .clear : scrim(mode)
        track.isHidden = mode != .ring
        arc.isHidden = mode != .ring
        retry.isHidden = mode != .retry || bounds.width < 48
        arc.strokeEnd = CGFloat(ChatUploadBadgeRules.fraction(phase) ?? 0)
        mode == .spinner ? spinner.startAnimating() : spinner.stopAnimating()
        accessibilityLabel = ChatUploadBadgeRules.speech(phase)
        isAccessibilityElement = mode != .none
    }

    private func scrim(_ mode: ChatUploadBadgeMode) -> UIColor {
        mode == .retry ? UIColor.r4(\.failed).withAlphaComponent(0.4) : UIColor.r4(\.ground).withAlphaComponent(0.55)
    }

    private func applyTheme() {
        track.strokeColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        arc.strokeColor = UIColor.r4(\.text).resolvedColor(with: traitCollection).cgColor
        retry.textColor = .r4(\.text)
        spinner.color = .r4(\.muted)
        show(shown)
    }
}

enum ChatUploadBadgeMode: Equatable {
    case none, ring, spinner, retry
}

enum ChatUploadBadgeRules {
    static let lineWidth: CGFloat = 2

    static func mode(_ phase: UploadPhase) -> ChatUploadBadgeMode {
        switch phase {
        case .ready: .none
        case .failed: .retry
        case .uploading(_, let total): total > 0 ? .ring : .spinner
        }
    }

    static func fraction(_ phase: UploadPhase) -> Float? {
        guard case .uploading(let sent, let total) = phase, total > 0 else {
            return nil
        }

        return min(1, Float(sent) / Float(total))
    }

    /* ring fits a 28 pt chip and a 96 pt tile */
    static func ringRadius(side: CGFloat) -> CGFloat {
        max(6, min(14, side * 0.2))
    }

    static func speech(_ phase: UploadPhase) -> String? {
        switch phase {
        case .ready: nil
        case .failed: "Upload failed. Double tap to retry."
        case .uploading: "Uploading"
        }
    }
}
