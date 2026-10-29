import UIKit

final class ChatHeaderView: UIView {
    let back = UIButton(type: .system)
    let stop = UIButton(type: .system)
    private let title = UILabel()
    private let ring = StatusRingView()
    private let context = ChatContextRing()
    private let mark = AgentMarkView(size: 16)
    private let rule = UIView()

    init() {
        super.init(frame: .zero)
        back.setImage(LucideIcon.arrowLeft.image, for: .normal)
        back.tintColor = .r4(\.text)
        back.accessibilityLabel = "Back"
        title.numberOfLines = 2
        title.lineBreakMode = .byTruncatingTail
        title.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        stop.setTitle("Stop", for: .normal)
        stop.titleLabel?.font = R4Font.ui(14, .medium, style: .subheadline)
        stop.setTitleColor(.r4(\.failed), for: .normal)
        stop.contentEdgeInsets = UIEdgeInsets(top: 6, left: 10, bottom: 6, right: 10)
        stop.layer.borderWidth = 1 / UIScreen.main.scale
        stop.isHidden = true
        stop.setContentCompressionResistancePriority(.required, for: .horizontal)
        stop.setContentHuggingPriority(.required, for: .horizontal)
        for fixed in [ring, context, mark] {
            fixed.setContentCompressionResistancePriority(.required, for: .horizontal)
        }

        let row = UIStackView(arrangedSubviews: [back, title, ring, context, mark, stop])

        row.spacing = 10
        row.alignment = .center
        row.pin(to: self, top: 8, bottom: 8, side: 8)
        back.widthAnchor.constraint(equalToConstant: 44).isActive = true
        back.heightAnchor.constraint(equalToConstant: 44).isActive = true
        rule.translatesAutoresizingMaskIntoConstraints = false
        addSubview(rule)
        NSLayoutConstraint.activate([
            rule.leadingAnchor.constraint(equalTo: leadingAnchor),
            rule.trailingAnchor.constraint(equalTo: trailingAnchor),
            rule.bottomAnchor.constraint(equalTo: bottomAnchor),
            rule.heightAnchor.constraint(equalToConstant: 1 / UIScreen.main.scale),
        ])
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatHeaderView, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ header: ChatHeader, status: CardStatus) {
        let text = NSMutableAttributedString()

        if let project = header.projectName {
            text.append(NSAttributedString(string: "\(project) \u{203A} ", attributes: [
                .font: R4Font.ui(13, .regular, style: .footnote), .foregroundColor: UIColor.r4(\.muted),
            ]))
        }

        text.append(NSAttributedString(string: header.title, attributes: [
            .font: R4Font.ui(15, .medium), .foregroundColor: UIColor.r4(\.text),
        ]))
        title.attributedText = text
        ring.configure(status: status, steps: (0, 0), shelved: false)
        context.show(percent: header.contextPercent)
        mark.configure(header.agent)
        stop.isHidden = !header.stopAvailable
        accessibilityLabel = "\(header.title), \(status.word)"
    }

    private func recolor() {
        rule.backgroundColor = .r4(\.line)
        backgroundColor = .r4(\.ground)
        stop.layer.cornerRadius = R4Theme.radii.button
        stop.layer.borderColor = UIColor.r4(\.failed).resolvedColor(with: traitCollection).cgColor
    }
}
