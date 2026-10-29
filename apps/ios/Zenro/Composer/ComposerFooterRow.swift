import UIKit

/* model, effort, permission and plan; the agent is shown, not switched */
final class ComposerFooterRow: UIView {
    var open: (ComposerSetting) -> Void = { _ in }
    private let model = ComposerChipButton(title: "Model", mono: true)
    private let effort = ComposerChipButton(title: "Effort", mono: true)
    private let permission = ComposerChipButton(title: "Ask")
    private let plan = ComposerChipButton(title: "Plan off")
    private let agent = UILabel()

    init() {
        super.init(frame: .zero)
        agent.font = R4Font.ui(12, .regular, style: .caption1)
        agent.textColor = .r4(\.faint)

        let scroll = ComposerChips.row([model, effort, permission, plan, agent])

        scroll.pin(to: self, top: 0, bottom: 0, side: 0)
        bind(model, .model)
        bind(effort, .effort)
        bind(permission, .permission)
        bind(plan, .plan)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ settings: ChatSettingsView) {
        model.setTitle(settings.model.isEmpty ? "Model" : settings.model, for: .normal)
        effort.setTitle(settings.effort.isEmpty ? "Effort" : settings.effort, for: .normal)
        permission.setTitle(settings.permissionOptions.first { $0.kind == settings.permission }?.label ?? "Permission", for: .normal)
        plan.setTitle(settings.plan ? "Plan on" : "Plan off", for: .normal)
        agent.text = settings.agent.displayName
        [model, effort, permission, plan].forEach { $0.isEnabled = settings.canChange }
    }

    private func bind(_ chip: ComposerChipButton, _ setting: ComposerSetting) {
        chip.addAction(UIAction { [weak self] _ in
            Haptics.tick()
            self?.open(setting)
        }, for: .touchUpInside)
    }
}
