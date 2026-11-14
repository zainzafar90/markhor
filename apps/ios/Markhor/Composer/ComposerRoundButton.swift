import UIKit

/* 40 pt circle on the card */
final class ComposerRoundButton: UIButton {
    init() {
        super.init(frame: .zero)

        let side = GlassMetrics.composerButton

        layer.cornerRadius = side / 2
        layer.cornerCurve = .continuous
        widthAnchor.constraint(equalToConstant: side).isActive = true
        heightAnchor.constraint(equalToConstant: side).isActive = true
        backgroundColor = ComposerPill.fill
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }
}

enum ComposerPill {
    static var fill: UIColor {
        GlassMetrics.reducesTransparency ? .r4(\.ground) : UIColor.r4(\.raised).withAlphaComponent(0.7)
    }
}
