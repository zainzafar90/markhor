import UIKit

/* three floating pieces; the transcript scrolls beneath */
final class ChatHeaderView: UIView {
    static let ringDiameter: CGFloat = 18

    let back = UIButton(type: .system)
    let more = UIButton(type: .system)
    var onFiles: () -> Void = {}
    var onChanges: () -> Void = {}
    var showsBack = true {
        didSet { setNeedsLayout() }
    }

    private let backPill = GlassSurface(.capsule)
    private let titlePill = GlassSurface(.capsule)
    private let statusPill = GlassSurface(.capsule)
    private let title = UILabel()
    private let subtitle = UILabel()
    private let ring = StatusRingView(diameter: ChatHeaderView.ringDiameter)
    private var items: [ChatHeaderMenuItem] = []

    init() {
        super.init(frame: .zero)
        buildBack()
        buildTitle()
        buildStatus()
        [backPill, titlePill, statusPill].forEach(addSubview)
        accessibilityElements = [back, titlePill, ring, more]
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: ChatHeaderView, _) in
            view.recolor()
        }
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (view: ChatHeaderView, _) in
            view.invalidateIntrinsicContentSize()
            view.setNeedsLayout()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var intrinsicContentSize: CGSize {
        CGSize(width: UIView.noIntrinsicMetric, height: GlassMetrics.headerHeight(for: traitCollection.preferredContentSizeCategory))
    }

    func show(_ header: ChatHeader, status: CardStatus) {
        title.text = header.title
        subtitle.text = ChatHeaderRules.subtitle(project: header.projectName, agent: header.agent.displayName)
        titlePill.accessibilityLabel = [header.title, subtitle.text].compactMap { $0 }.joined(separator: ", ")
        ring.accessibilityLabel = "Status"
        ring.accessibilityValue = status.word
        ring.configure(
            status: ChatBackgroundRules.markStatus(status, tasks: Int(header.backgroundRunning)),
            steps: (0, 0), shelved: false
        )

        let next = ChatHeaderRules.menuItems(contextPercent: header.contextPercent)

        if next != items {
            items = next
            more.menu = ChatHeaderMenu.build(next, files: { [weak self] in self?.onFiles() }, changes: { [weak self] in self?.onChanges() })
        }
    }

    override func layoutSubviews() {
        super.layoutSubviews()

        let side = GlassMetrics.pieceHeight(for: traitCollection.preferredContentSizeCategory)
        let edge = GlassMetrics.edgeInset
        let gap = GlassMetrics.pieceGap
        let top = GlassMetrics.topGap

        backPill.isHidden = !showsBack
        backPill.frame = CGRect(x: edge, y: top, width: side, height: side)
        statusPill.frame = CGRect(x: bounds.width - edge - 2 * side, y: top, width: 2 * side, height: side)

        let start = showsBack ? backPill.frame.maxX + gap : edge
        let span = statusPill.frame.minX - gap - start
        let width = GlassMetrics.titleWidth(available: span)

        titlePill.frame = CGRect(x: start + (span - width) / 2, y: top, width: width, height: side)
    }

    /* gaps between pieces pass touches to the transcript */
    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let hit = super.hitTest(point, with: event)

        return hit === self ? nil : hit
    }

    private func buildBack() {
        back.setImage(LucideIcon.chevronLeft.image(size: 22), for: .normal)
        back.accessibilityLabel = "Back"
        back.translatesAutoresizingMaskIntoConstraints = false
        backPill.content.addSubview(back)
        fill(backPill.content, with: back)
    }

    private func buildTitle() {
        title.font = R4Font.ui(15, .semibold, style: .headline)
        subtitle.font = R4Font.ui(12, .regular, style: .caption1)

        let text = UIStackView(arrangedSubviews: [title, subtitle])

        for label in [title, subtitle] {
            label.lineBreakMode = .byTruncatingTail
            label.textAlignment = .center
            label.adjustsFontForContentSizeCategory = true
            label.maximumContentSizeCategory = .extraExtraExtraLarge
        }

        text.axis = .vertical
        text.alignment = .fill
        text.isUserInteractionEnabled = false
        text.translatesAutoresizingMaskIntoConstraints = false
        titlePill.content.addSubview(text)
        NSLayoutConstraint.activate([
            text.leadingAnchor.constraint(equalTo: titlePill.content.leadingAnchor, constant: 14),
            text.trailingAnchor.constraint(equalTo: titlePill.content.trailingAnchor, constant: -14),
            text.centerYAnchor.constraint(equalTo: titlePill.content.centerYAnchor),
        ])
        titlePill.isAccessibilityElement = true
        titlePill.accessibilityTraits = .header
    }

    private func buildStatus() {
        more.setImage(LucideIcon.ellipsis.image(size: 22), for: .normal)
        more.accessibilityLabel = "More"
        more.showsMenuAsPrimaryAction = true
        ring.isAccessibilityElement = true
        ring.accessibilityTraits = .staticText

        let holder = UIView()

        ring.translatesAutoresizingMaskIntoConstraints = false
        holder.addSubview(ring)
        NSLayoutConstraint.activate([
            ring.centerXAnchor.constraint(equalTo: holder.centerXAnchor),
            ring.centerYAnchor.constraint(equalTo: holder.centerYAnchor),
        ])

        let row = UIStackView(arrangedSubviews: [holder, more])

        row.distribution = .fillEqually
        row.alignment = .fill
        row.translatesAutoresizingMaskIntoConstraints = false
        statusPill.content.addSubview(row)
        fill(statusPill.content, with: row)
    }

    private func fill(_ host: UIView, with view: UIView) {
        NSLayoutConstraint.activate([
            view.topAnchor.constraint(equalTo: host.topAnchor),
            view.bottomAnchor.constraint(equalTo: host.bottomAnchor),
            view.leadingAnchor.constraint(equalTo: host.leadingAnchor),
            view.trailingAnchor.constraint(equalTo: host.trailingAnchor),
        ])
    }

    private func recolor() {
        back.tintColor = .r4(\.text)
        more.tintColor = .r4(\.text)
        title.textColor = .r4(\.text)
        subtitle.textColor = .r4(\.muted)
    }
}
