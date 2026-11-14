import UIKit

/* settings, title, and one pill of usage and filter */
final class DeckTopBar: UIView {
    let settings = UIButton(type: .system)
    let usage = UIButton(type: .system)
    let filter = UIButton(type: .system)
    private let settingsPill = GlassSurface(.capsule)
    private let trailPill = GlassSurface(.capsule)
    private let title = UILabel()
    private let dot = UIView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        title.text = "Inbox"
        title.font = R4Font.ui(20, .semibold, style: .title3)
        title.maximumContentSizeCategory = .extraExtraExtraLarge
        title.adjustsFontForContentSizeCategory = true
        title.textAlignment = .center
        title.lineBreakMode = .byTruncatingTail
        title.accessibilityTraits = .header
        dot.layer.cornerRadius = 4
        settings.setImage(LucideIcon.sliders.image(size: 22), for: .normal)
        settings.accessibilityLabel = "Settings"
        filter.setImage(LucideIcon.listFilter.image(size: 22), for: .normal)
        filter.accessibilityLabel = "Filter by machine"
        filter.showsMenuAsPrimaryAction = true
        usage.accessibilityIdentifier = "usage-pill"
        embed(settings, in: settingsPill)

        let row = UIStackView(arrangedSubviews: [usage, filter])

        row.distribution = .fillEqually
        embed(row, in: trailPill)
        [settingsPill, trailPill, title, dot].forEach(addSubview)
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (bar: DeckTopBar, _) in
            bar.recolor()
        }
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (bar: DeckTopBar, _) in
            bar.invalidateIntrinsicContentSize()
            bar.setNeedsLayout()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var intrinsicContentSize: CGSize {
        CGSize(width: UIView.noIntrinsicMetric, height: GlassMetrics.headerHeight(for: traitCollection.preferredContentSizeCategory))
    }

    override func layoutSubviews() {
        super.layoutSubviews()

        let side = GlassMetrics.pieceHeight(for: traitCollection.preferredContentSizeCategory)
        let edge = GlassMetrics.edgeInset + 4
        let top = GlassMetrics.topGap

        settingsPill.frame = CGRect(x: edge, y: top, width: side, height: side)
        trailPill.frame = CGRect(x: bounds.width - edge - 2 * side, y: top, width: 2 * side, height: side)

        let room = trailPill.frame.minX - settingsPill.frame.maxX - 2 * GlassMetrics.pieceGap
        let width = min(max(room, 0), title.intrinsicContentSize.width)

        title.frame = CGRect(x: (bounds.width - width) / 2, y: top, width: width, height: side)
        dot.frame = CGRect(x: title.frame.minX - 14, y: top + (side - 8) / 2, width: 8, height: 8)
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let hit = super.hitTest(point, with: event)

        return hit === self ? nil : hit
    }

    func show(connection state: ConnectionState, usage island: UsageIsland?) {
        dot.isHidden = state == .connected
        dot.backgroundColor = state.dot
        dot.accessibilityLabel = state.word
        showUsage(island)
    }

    func show(machines: [ServerSummary], selected: String?, pick: @escaping (String?) -> Void) {
        let all = UIAction(title: "All machines", state: selected == nil ? .on : .off) { _ in pick(nil) }
        let each = machines.map { server in
            UIAction(title: server.name, image: ServerMachineKind.of(name: server.name, host: server.host).icon.image,
                     state: selected == server.id ? .on : .off) { _ in pick(server.id) }
        }

        filter.menu = UIMenu(children: [all] + each)
        filter.tintColor = selected == nil ? .r4(\.text) : .r4(\.accent)
    }

    private func showUsage(_ island: UsageIsland?) {
        guard let limit = island?.primary else {
            usage.setImage(LucideIcon.gauge.image(size: 22), for: .normal)
            usage.setAttributedTitle(nil, for: .normal)
            usage.tintColor = .r4(\.text)
            usage.accessibilityLabel = "Usage"
            return
        }

        let tone = DeckUsageTone.color(limit.level)
        let font = UIFontMetrics(forTextStyle: .footnote).scaledFont(for: .monospacedSystemFont(ofSize: 13, weight: .medium), maximumPointSize: 16)

        usage.setImage(nil, for: .normal)
        usage.setAttributedTitle(NSAttributedString(string: "\(limit.percent)%", attributes: [.font: font, .foregroundColor: tone]), for: .normal)
        usage.accessibilityLabel = "\(limit.label), \(limit.percent) percent, resets in \(limit.resetText)"
    }

    private func embed(_ view: UIView, in pill: GlassSurface) {
        view.translatesAutoresizingMaskIntoConstraints = false
        pill.content.addSubview(view)
        NSLayoutConstraint.activate([
            view.topAnchor.constraint(equalTo: pill.content.topAnchor),
            view.bottomAnchor.constraint(equalTo: pill.content.bottomAnchor),
            view.leadingAnchor.constraint(equalTo: pill.content.leadingAnchor),
            view.trailingAnchor.constraint(equalTo: pill.content.trailingAnchor),
        ])
    }

    private func recolor() {
        settings.tintColor = .r4(\.text)
        title.textColor = .r4(\.text)
    }
}

enum DeckUsageTone {
    static func color(_ level: LimitLevel) -> UIColor {
        switch level {
        case .ok: .r4(\.text)
        case .warning: .r4(\.needsYou)
        case .critical: .r4(\.failed)
        }
    }
}
