import UIKit

/* quiet rounded container for header actions */
final class HeaderActionGroup: UIView {
    init(_ buttons: [UIButton]) {
        super.init(frame: .zero)

        let stack = UIStackView(arrangedSubviews: buttons)
        let pad = HeaderMetrics.endPadding

        stack.alignment = .center
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        layer.borderWidth = 1 / UIScreen.main.scale
        NSLayoutConstraint.activate([
            heightAnchor.constraint(equalToConstant: HeaderMetrics.pillHeight),
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: pad),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -pad),
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
        ])
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: HeaderActionGroup, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        layer.cornerRadius = bounds.height / 2
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        TapArea.hit(super.hitTest(point, with: event), at: point, in: self, among: TapArea.controls(in: self))
    }

    private func recolor() {
        backgroundColor = .r4(\.raised)
        layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
    }
}
