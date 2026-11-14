import UIKit

/* Steer only when the core allows it */
final class ComposerModeChip: UIButton {
    var onPick: (SendMode) -> Void = { _ in }

    init() {
        super.init(frame: .zero)
        var config = UIButton.Configuration.plain()

        config.image = LucideIcon.chevronDown.image
        config.imagePlacement = .trailing
        config.imagePadding = 4
        config.preferredSymbolConfigurationForImage = UIImage.SymbolConfiguration(pointSize: 10)
        config.contentInsets = NSDirectionalEdgeInsets(top: 6, leading: 14, bottom: 6, trailing: 12)
        config.baseForegroundColor = .r4(\.muted)
        configuration = config
        showsMenuAsPrimaryAction = true
        layer.cornerCurve = .continuous
        setContentCompressionResistancePriority(.required, for: .horizontal)
        heightAnchor.constraint(equalToConstant: GlassMetrics.composerButton).isActive = true
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (chip: ComposerModeChip, _) in
            chip.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(mode: SendMode, steer: SteerAvailability) {
        var config = configuration

        config?.attributedTitle = AttributedString(
            mode == .steer ? "Steer" : "Queue",
            attributes: AttributeContainer([.font: R4Font.ui(13, .medium, style: .footnote)])
        )
        configuration = config
        menu = UIMenu(children: [
            UIAction(title: "Queue for next turn", state: mode == .queue ? .on : .off) { [weak self] _ in self?.onPick(.queue) },
            steerAction(mode: mode, steer: steer),
        ])
    }

    private func steerAction(mode: SendMode, steer: SteerAvailability) -> UIAction {
        var ready = false
        var reason: String?

        switch steer {
        case .ready: ready = true
        case .off(let why): reason = why
        case .hidden(let why): reason = why
        }

        return UIAction(
            title: "Steer now", subtitle: ready ? "Deliver into the running turn" : reason,
            attributes: ready ? [] : .disabled, state: mode == .steer ? .on : .off
        ) { [weak self] _ in self?.onPick(.steer) }
    }

    private func recolor() {
        layer.cornerRadius = GlassMetrics.composerButton / 2
        backgroundColor = ComposerPill.fill
    }
}
