import UIKit

/* Stop shows only while running */
final class ChatHeaderView: UIView {
    let back = HeaderGlyph.button("arrow.left", label: "Back", width: HeaderMetrics.hitHeight)
    let stop = UIButton(type: .system)
    let changes = HeaderGlyph.button("arrow.triangle.branch", label: "Changes")
    let files = HeaderGlyph.button("folder", label: "Files")
    private let title = UILabel()
    private let subtitle = UILabel()
    private let ring = StatusRingView(diameter: HeaderMetrics.markDiameter)
    private let context = ChatContextRing()
    private let rule = UIView()

    init() {
        super.init(frame: .zero)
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

        let titleRow = UIStackView(arrangedSubviews: [title, ring, UIView()])
        let subRow = UIStackView(arrangedSubviews: [subtitle, context, UIView()])

        [titleRow, subRow].forEach {
            $0.spacing = 6
            $0.alignment = .center

            if let filler = $0.arrangedSubviews.last {
                filler.setContentHuggingPriority(UILayoutPriority(1), for: .horizontal)
                filler.setContentCompressionResistancePriority(UILayoutPriority(1), for: .horizontal)
            }
        }

        let text = UIStackView(arrangedSubviews: [titleRow, subRow])

        text.axis = .vertical
        text.spacing = 1
        text.setContentHuggingPriority(.defaultLow, for: .horizontal)

        let group = HeaderActionGroup([files, changes])
        let row = UIStackView(arrangedSubviews: [back, text, stop, group])

        group.setContentCompressionResistancePriority(.required, for: .horizontal)
        row.spacing = 8
        row.alignment = .center
        row.pin(to: self, top: 6, bottom: 6, side: 12)
        rule.translatesAutoresizingMaskIntoConstraints = false
        addSubview(rule)
        NSLayoutConstraint.activate([
            rule.leadingAnchor.constraint(equalTo: leadingAnchor),
            rule.trailingAnchor.constraint(equalTo: trailingAnchor),
            rule.bottomAnchor.constraint(equalTo: bottomAnchor),
            rule.heightAnchor.constraint(equalToConstant: 1 / UIScreen.main.scale),
        ])
        recolor()
        sizeMark()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatHeaderView, _) in
            view.recolor()
        }
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (view: ChatHeaderView, _) in
            view.sizeMark()
        }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        alignBack()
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

    private func sizeMark() {
        ring.setDiameter(HeaderMetrics.markSize(for: traitCollection.preferredContentSizeCategory))
        ring.transform = CGAffineTransform(translationX: 0, y: HeaderMetrics.capCentreShift(of: title.font))
    }

    private func alignBack() {
        guard let parent = back.superview, !back.isHidden else {
            return
        }

        back.transform = .identity

        let target = title.convert(CGPoint(x: 0, y: title.bounds.midY + HeaderMetrics.capCentreShift(of: title.font)), to: self).y
        let current = parent.convert(back.center, to: self).y

        back.transform = CGAffineTransform(translationX: 0, y: target - current)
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
