import UIKit

/* Stop shows only while running */
final class ChatHeaderView: UIView {
    let back = UIButton(type: .system)
    let stop = UIButton(type: .system)
    let changes = UIButton(type: .system)
    let files = UIButton(type: .system)
    private let title = UILabel()
    private let subtitle = UILabel()
    private let ring = StatusRingView()
    private let context = ChatContextRing()
    private let rule = UIView()

    init() {
        super.init(frame: .zero)
        back.setImage(LucideIcon.arrowLeft.image, for: .normal)
        back.accessibilityLabel = "Back"
        changes.setImage(LucideIcon.gitBranch.image, for: .normal)
        changes.accessibilityLabel = "Changes"
        files.setImage(LucideIcon.folder.image, for: .normal)
        files.accessibilityLabel = "Files"
        title.font = R4Font.ui(17, .semibold, style: .headline)
        subtitle.font = R4Font.ui(13, .regular, style: .footnote)
        [title, subtitle].forEach {
            $0.lineBreakMode = .byTruncatingTail
            $0.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
            $0.setContentHuggingPriority(UILayoutPriority(249), for: .horizontal)
        }

        stop.setTitle("Stop", for: .normal)
        stop.titleLabel?.font = R4Font.ui(14, .medium, style: .subheadline)
        stop.contentEdgeInsets = UIEdgeInsets(top: 6, left: 10, bottom: 6, right: 10)
        stop.layer.borderWidth = 1 / UIScreen.main.scale
        stop.isHidden = true
        stop.setContentCompressionResistancePriority(.required, for: .horizontal)
        stop.setContentHuggingPriority(.required, for: .horizontal)
        [ring, context].forEach {
            $0.setContentCompressionResistancePriority(.required, for: .horizontal)
            $0.setContentHuggingPriority(.required, for: .horizontal)
        }

        let text = UIStackView(arrangedSubviews: [title, subtitle])

        text.axis = .vertical
        text.spacing = 1
        text.setContentHuggingPriority(.defaultLow, for: .horizontal)

        let spacer = UIView()
        let row = UIStackView(arrangedSubviews: [back, text, spacer, ring, context, files, changes, stop])

        spacer.setContentHuggingPriority(UILayoutPriority(1), for: .horizontal)
        spacer.setContentCompressionResistancePriority(UILayoutPriority(1), for: .horizontal)

        row.spacing = 10
        row.alignment = .center
        row.pin(to: self, top: 6, bottom: 6, side: 8)
        row.setCustomSpacing(4, after: back)
        back.widthAnchor.constraint(equalToConstant: 44).isActive = true
        files.widthAnchor.constraint(equalToConstant: 44).isActive = true
        files.heightAnchor.constraint(equalToConstant: 44).isActive = true
        changes.widthAnchor.constraint(equalToConstant: 44).isActive = true
        changes.heightAnchor.constraint(equalToConstant: 44).isActive = true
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
        title.text = header.title
        subtitle.text = [header.projectName, header.agent.displayName].compactMap { $0 }.joined(separator: " \u{00B7} ")
        ring.configure(
            status: ChatBackgroundRules.markStatus(status, tasks: Int(header.backgroundTotal)),
            steps: (0, 0), shelved: false
        )
        context.show(percent: header.contextPercent)
        stop.isHidden = !header.running
        accessibilityLabel = "\(header.title), \(status.word)"
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        TapArea.hit(super.hitTest(point, with: event), at: point, in: self, among: TapArea.controls(in: self))
    }

    private func recolor() {
        back.tintColor = .r4(\.text)
        changes.tintColor = .r4(\.text)
        files.tintColor = .r4(\.text)
        title.textColor = .r4(\.text)
        subtitle.textColor = .r4(\.muted)
        stop.setTitleColor(.r4(\.failed), for: .normal)
        rule.backgroundColor = .r4(\.line)
        backgroundColor = .r4(\.ground)
        stop.layer.cornerRadius = R4Theme.radii.button
        stop.layer.borderColor = UIColor.r4(\.failed).resolvedColor(with: traitCollection).cgColor
    }
}
