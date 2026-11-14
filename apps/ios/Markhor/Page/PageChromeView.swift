import UIKit

/* floating bar; the label stays above any page content */
final class PageChromeView: UIView {
    let close = UIButton(type: .system)
    let reload = UIButton(type: .system)
    private let closePill = GlassSurface(.capsule)
    private let reloadPill = GlassSurface(.capsule)
    private let titlePill = GlassSurface(.capsule)
    private let title = UILabel()
    private let label = UILabel()

    init() {
        super.init(frame: .zero)
        buildButton(close, in: closePill, symbol: "xmark", name: "Close")
        buildButton(reload, in: reloadPill, symbol: "arrow.clockwise", name: "Reload")
        buildTitle()
        [closePill, titlePill, reloadPill].forEach(addSubview)
        accessibilityElements = [close, titlePill, reload]
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (view: PageChromeView, _) in
            view.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override var intrinsicContentSize: CGSize {
        CGSize(width: UIView.noIntrinsicMetric, height: GlassMetrics.headerHeight(for: traitCollection.preferredContentSizeCategory))
    }

    func show(title text: String) {
        title.text = text
        titlePill.accessibilityLabel = "\(text), \(PagePlayerRules.label)"
    }

    override func layoutSubviews() {
        super.layoutSubviews()

        let side = GlassMetrics.pieceHeight(for: traitCollection.preferredContentSizeCategory)
        let edge = GlassMetrics.edgeInset
        let gap = GlassMetrics.pieceGap
        let top = GlassMetrics.topGap
        let start = edge + side + gap
        let span = bounds.width - edge - side - gap - start

        closePill.frame = CGRect(x: edge, y: top, width: side, height: side)
        reloadPill.frame = CGRect(x: bounds.width - edge - side, y: top, width: side, height: side)
        titlePill.frame = CGRect(x: start, y: top, width: max(span, 0), height: side)
        [close, reload].forEach { $0.frame = $0.superview?.bounds ?? .zero }
        title.frame = CGRect(x: 16, y: 5, width: titlePill.bounds.width - 32, height: 19)
        label.frame = CGRect(x: 16, y: 24, width: titlePill.bounds.width - 32, height: 14)
    }

    private func buildButton(_ button: UIButton, in pill: GlassSurface, symbol: String, name: String) {
        button.setImage(UIImage(systemName: symbol, withConfiguration: UIImage.SymbolConfiguration(pointSize: 15, weight: .semibold)), for: .normal)
        button.accessibilityLabel = name
        pill.content.addSubview(button)
    }

    private func buildTitle() {
        title.font = R4Font.ui(14, .semibold, style: .subheadline)
        title.lineBreakMode = .byTruncatingTail
        label.text = PagePlayerRules.label
        label.font = R4Font.ui(11, .regular, style: .caption2)
        titlePill.content.addSubview(title)
        titlePill.content.addSubview(label)
        titlePill.isAccessibilityElement = true
    }

    private func recolor() {
        [close, reload].forEach { $0.tintColor = .r4(\.text) }
        title.textColor = .r4(\.text)
        label.textColor = .r4(\.muted)
    }
}
