import UIKit

final class ComposerBar: UIView, UITextViewDelegate {
    var actions: ComposerActions
    let field = ComposerTextView()
    private let queue = ComposerQueueView()
    private let strip = ComposerStagedStrip()
    private let quick = ComposerQuickRow()
    private let footer = ComposerFooterRow()
    private let attach = UIButton(type: .system)
    private let action = UIButton(type: .system)
    private let modeChip = ComposerChipButton(title: "Queue")
    private let box = UIView()
    private let modeRow = UIStackView()
    private let rule = UIView()
    private var mode: SendMode = .queue
    private var state: ComposerState?
    private var hasText = false

    init(actions: ComposerActions) {
        self.actions = actions
        super.init(frame: .zero)
        field.delegate = self
        build()
        wire()
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (bar: ComposerBar, _) in
            bar.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ next: ComposerState, staged: [StagedAttachment], settings: ChatSettingsView, models: ModelsView?, text: String) {
        state = next
        hasText = !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || !staged.isEmpty

        if field.text != text {
            field.text = text
        }

        queue.show(next.queued)
        strip.show(staged)
        quick.show(visible: text.isEmpty && !next.running, running: next.running)
        footer.show(settings, models: models)
        pickMode(next)
        styleAction(next)
    }

    func textViewDidChange(_ textView: UITextView) {
        field.refresh()
        actions.edit(textView.text)
    }

    func useSteer() {
        mode = .steer
        state.map(pickMode)
    }

    func prefill(_ text: String) {
        field.text = text
        field.becomeFirstResponder()
        actions.edit(text)
    }

    private func pickMode(_ next: ComposerState) {
        if case .ready = next.steer {
            modeChip.isHidden = !next.running
        } else {
            modeChip.isHidden = true
            mode = next.defaultMode
        }

        modeRow.isHidden = modeChip.isHidden
        modeChip.setTitle(mode == .steer ? "Steer" : "Queue", for: .normal)
    }

    private func styleAction(_ next: ComposerState) {
        let stopping = next.running && !hasText
        let icon = stopping ? LucideIcon.square : .arrowUp

        action.setImage(icon.image, for: .normal)
        action.accessibilityLabel = stopping ? "Stop" : (mode == .steer ? "Steer" : (next.running ? "Queue" : "Send"))
        action.isEnabled = stopping ? !next.stopping && next.stopRunId != nil : next.canSend
        action.backgroundColor = action.isEnabled ? .r4(\.text) : .r4(\.raised)
        action.tintColor = action.isEnabled ? .r4(\.ground) : .r4(\.faint)
    }

    private func wire() {
        quick.pick = { [weak self] text in self?.prefill(text) }
        queue.remove = { [weak self] in self?.actions.removeQueued($0) }
        queue.sendNow = { [weak self] in self?.actions.sendNow($0) }
        strip.remove = { [weak self] in self?.actions.removeStaged($0) }
        footer.open = { [weak self] in self?.actions.setting($0) }
        attach.addAction(UIAction { [weak self] _ in self?.actions.attach() }, for: .touchUpInside)
        modeChip.addAction(UIAction { [weak self] _ in
            Haptics.tick()
            self?.mode = self?.mode == .steer ? .queue : .steer
            self?.state.map { self?.pickMode($0) }
        }, for: .touchUpInside)
        action.addAction(UIAction { [weak self] _ in self?.actionTapped() }, for: .touchUpInside)
    }

    private func actionTapped() {
        if state?.running == true, !hasText {
            actions.stop()
        } else {
            actions.send(mode)
        }
    }

    private func build() {
        attach.setImage(LucideIcon.paperclip.image, for: .normal)
        attach.accessibilityLabel = "Attach"
        action.layer.cornerRadius = 18
        box.layer.borderWidth = 1 / UIScreen.main.scale
        box.addSubview(field)
        field.pin(to: box, top: 0, bottom: 0, side: 10)

        let input = UIStackView(arrangedSubviews: [attach, box, action])
        modeRow.addArrangedSubview(modeChip)
        modeRow.addArrangedSubview(UIView())
        let column = UIStackView(arrangedSubviews: [queue, strip, quick, modeRow, input, footer])

        input.spacing = 6
        input.alignment = .bottom
        modeRow.layoutMargins = UIEdgeInsets(top: 0, left: 12, bottom: 0, right: 12)
        modeRow.isLayoutMarginsRelativeArrangement = true
        column.axis = .vertical
        column.spacing = 8
        column.setCustomSpacing(8, after: input)
        column.pin(to: self, top: 10, bottom: 6, side: 0)
        queue.layoutMargins = UIEdgeInsets(top: 0, left: 14, bottom: 0, right: 8)
        queue.isLayoutMarginsRelativeArrangement = true
        input.layoutMargins = UIEdgeInsets(top: 0, left: 6, bottom: 0, right: 12)
        input.isLayoutMarginsRelativeArrangement = true
        [attach, action].forEach { $0.widthAnchor.constraint(equalToConstant: 36).isActive = true }
        [attach, action].forEach { $0.heightAnchor.constraint(equalToConstant: 36).isActive = true }
        rule.translatesAutoresizingMaskIntoConstraints = false
        addSubview(rule)
        NSLayoutConstraint.activate([
            rule.topAnchor.constraint(equalTo: topAnchor),
            rule.leadingAnchor.constraint(equalTo: leadingAnchor),
            rule.trailingAnchor.constraint(equalTo: trailingAnchor),
            rule.heightAnchor.constraint(equalToConstant: 1 / UIScreen.main.scale),
        ])
    }

    private func recolor() {
        backgroundColor = .r4(\.panel)
        rule.backgroundColor = .r4(\.line)
        attach.tintColor = .r4(\.muted)
        box.layer.cornerRadius = R4Theme.radii.composer
        box.layer.borderColor = UIColor.r4(\.strongLine).resolvedColor(with: traitCollection).cgColor
        box.backgroundColor = .r4(\.card)
        state.map(styleAction)
    }
}
