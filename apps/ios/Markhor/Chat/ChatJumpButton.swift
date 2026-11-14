import UIKit

/* 32 pt round mark inside a 44 pt hit area */
final class ChatJumpButton: UIControl {
    private let disc = UIView()
    private let arrow = UIImageView(image: UIImage(systemName: "arrow.down"))
    private let dots = UIStackView()
    private var glyph = ChatJumpGlyph.arrow

    override init(frame: CGRect) {
        super.init(frame: frame)
        buildDisc()
        buildDots()
        accessibilityLabel = "Jump to bottom"
        accessibilityTraits = .button
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (button: ChatJumpButton, _) in
            button.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var isHighlighted: Bool {
        didSet { disc.alpha = isHighlighted ? 0.6 : 1 }
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        pulse()
    }

    func show(working: Bool) {
        glyph = ChatJumpRules.glyph(working: working)
        arrow.isHidden = glyph != .arrow
        dots.isHidden = glyph != .dots
        accessibilityValue = ChatJumpRules.accessibilityValue(working: working)
        pulse()
    }

    private func buildDisc() {
        disc.isUserInteractionEnabled = false
        disc.layer.cornerRadius = 16
        disc.layer.borderWidth = 1 / UIScreen.main.scale
        arrow.preferredSymbolConfiguration = UIImage.SymbolConfiguration(pointSize: 13, weight: .semibold)
        arrow.contentMode = .center
        disc.translatesAutoresizingMaskIntoConstraints = false
        arrow.translatesAutoresizingMaskIntoConstraints = false
        addSubview(disc)
        disc.addSubview(arrow)
        NSLayoutConstraint.activate([
            widthAnchor.constraint(equalToConstant: 44),
            heightAnchor.constraint(equalToConstant: 44),
            disc.centerXAnchor.constraint(equalTo: centerXAnchor),
            disc.centerYAnchor.constraint(equalTo: centerYAnchor),
            disc.widthAnchor.constraint(equalToConstant: 32),
            disc.heightAnchor.constraint(equalToConstant: 32),
            arrow.centerXAnchor.constraint(equalTo: disc.centerXAnchor),
            arrow.centerYAnchor.constraint(equalTo: disc.centerYAnchor),
        ])
    }

    private func buildDots() {
        dots.spacing = 3
        dots.isHidden = true
        dots.translatesAutoresizingMaskIntoConstraints = false
        disc.addSubview(dots)
        dots.centerXAnchor.constraint(equalTo: disc.centerXAnchor).isActive = true
        dots.centerYAnchor.constraint(equalTo: disc.centerYAnchor).isActive = true

        for _ in 0..<3 {
            let dot = UIView()

            dot.layer.cornerRadius = 2
            dot.widthAnchor.constraint(equalToConstant: 4).isActive = true
            dot.heightAnchor.constraint(equalToConstant: 4).isActive = true
            dots.addArrangedSubview(dot)
        }
    }

    private func pulse() {
        dots.arrangedSubviews.forEach {
            $0.layer.removeAllAnimations()
            $0.alpha = 1
        }

        guard glyph == .dots, window != nil, !UIAccessibility.isReduceMotionEnabled else {
            return
        }

        for (index, dot) in dots.arrangedSubviews.enumerated() {
            UIView.animate(
                withDuration: 0.5, delay: Double(index) * 0.15,
                options: [.repeat, .autoreverse, .curveEaseInOut]
            ) { dot.alpha = 0.25 }
        }
    }

    private func recolor() {
        disc.backgroundColor = .r4(\.raised)
        disc.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        arrow.tintColor = .r4(\.muted)
        dots.arrangedSubviews.forEach { $0.backgroundColor = .r4(\.muted) }
    }
}
