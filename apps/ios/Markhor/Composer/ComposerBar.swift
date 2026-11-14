/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

final class ComposerBar: UIView, UITextViewDelegate {
    var actions: ComposerActions
    let field = ComposerTextView()
    let queue = ComposerQueueView()
    let closing = ComposerClosingBox()
    let artifacts = ChatArtifactsChip()
    let suggestions = ComposerSuggestView()
    let noticeLabel = UILabel()
    let setAside = UIButton(type: .system)
    let strip = ComposerStagedStrip()
    let mentions = ComposerMentionStrip()
    let quick = ComposerQuickRow()
    let surface = UIView()
    let fieldRow = UIStackView()
    let bottomRow = UIStackView()
    let attach = UIButton(type: .system)
    let mic = UIButton(type: .system)
    let send = ComposerSendButton()
    let dictation = ComposerDictation()
    var dictationSplit = (prefix: "", suffix: "")
    var voiceNote: String?
    let model = ComposerModelChip()
    let modeChip = ComposerModeChip()
    private var mode: SendMode = .queue
    private var state: ComposerState?
    private var isCard = false
    private var hasContent = false
    private var quickAllowed = false
    var trigger: ComposerTrigger?
    var shownTrigger: ComposerTrigger?
    var suggestTask: Task<Void, Never>?

    init(actions: ComposerActions) {
        self.actions = actions
        super.init(frame: .zero)
        field.delegate = self
        build()
        buildMic()
        installSuggestions()
        wire()
        recolor()
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (bar: ComposerBar, _) in
            bar.recolor()
        }
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    func show(_ next: ComposerState, staged: [StagedAttachment], settings: ChatSettingsView, text: String, quickAllowed: Bool, notice: String?) {
        state = next
        self.quickAllowed = quickAllowed
        hasContent = !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || !staged.isEmpty

        if field.text != text {
            field.text = text
        }

        queue.show(next.queued)
        closing.show(next.closing)
        noticeLabel.text = notice ?? voiceNote
        noticeLabel.isHidden = noticeLabel.text == nil
        setAside.isHidden = !next.savedUnreadable
        strip.show(staged)
        mentions.show(text: text)
        model.show(agent: settings.agent, title: ComposerLabels.modelTitle(model: settings.modelLabel, effort: settings.effort), enabled: settings.canChange)
        pickMode(next)
        field.placeholderText = placeholder(next)
        updateMode(animated: window != nil)
    }

    func textViewDidChange(_ textView: UITextView) {
        dictation.stop(message: nil)
        field.refresh()
        mentions.show(text: textView.text)
        actions.edit(textView.text)
    }

    func textViewDidBeginEditing(_ textView: UITextView) {
        updateMode(animated: true)
    }

    func textViewDidEndEditing(_ textView: UITextView) {
        updateMode(animated: true)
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

    private var wantsCard: Bool {
        field.isFirstResponder || hasContent
    }

    private func pickMode(_ next: ComposerState) {
        if case .ready = next.steer {
            modeChip.show(mode: mode, steer: next.steer)
        } else {
            mode = next.defaultMode
            modeChip.show(mode: mode, steer: next.steer)
        }

        modeChip.isHidden = !next.running || !isCard
        styleAction(next)
    }

    private func styleAction(_ next: ComposerState) {
        if next.running, !hasContent {
            send.show(.stop, enabled: !next.stopping && next.stopRunId != nil)
        } else {
            send.show(next.running ? (mode == .steer ? .steer : .queue) : .send, enabled: next.canSend)
        }
    }

    private func updateMode(animated: Bool) {
        let card = wantsCard
        let showQuick = quickAllowed && field.isFirstResponder && !hasContent && state?.running == false && state?.closing == nil

        quick.isHidden = !showQuick
        state.map(pickMode)

        guard card != isCard else {
            return
        }

        isCard = card

        let change = {
            self.arrange(card: card)
            self.modeChip.isHidden = !(self.state?.running ?? false) || !card
            self.surface.layer.cornerRadius = card ? R4Theme.radii.composer : 26
            self.field.refresh()
            self.layoutIfNeeded()
            self.superview?.layoutIfNeeded()
        }

        guard animated, !UIAccessibility.isReduceMotionEnabled else {
            return change()
        }

        UIView.animate(withDuration: 0.15, delay: 0, options: [.allowUserInteraction, .beginFromCurrentState], animations: change)
    }

    private func wire() {
        quick.pick = { [weak self] text in self?.prefill(text) }
        closing.reply = { [weak self] in self?.actions.reply($0, $1) }
        queue.resolve = { [weak self] in self?.actions.resolve($0, $1) }
        queue.sendNow = { [weak self] in self?.actions.sendNow($0) }
        queue.edit = { [weak self] in self?.edit($0) }
        queue.editQueued = { [weak self] in self?.actions.editQueued($0) }
        mentions.remove = { [weak self] in self?.dropMention($0) }
        strip.remove = { [weak self] in self?.actions.removeStaged($0) }
        strip.open = { [weak self] in self?.actions.openStaged($0) }
        strip.retry = { [weak self] in self?.actions.retryStaged($0) }
        attach.addAction(UIAction { [weak self] _ in self?.actions.attach() }, for: .touchUpInside)
        model.addAction(UIAction { [weak self] _ in
            Haptics.tick()
            self?.actions.openSettings()
        }, for: .touchUpInside)
        modeChip.onPick = { [weak self] picked in
            Haptics.tick()
            self?.mode = picked
            self?.state.map { self?.pickMode($0) }
        }
        setAside.addAction(UIAction { [weak self] _ in self?.actions.setAside() }, for: .touchUpInside)
        send.addAction(UIAction { [weak self] _ in self?.sendTapped() }, for: .touchUpInside)
    }

    func stopDictation() {
        dictation.stop(message: nil)
    }

    private func sendTapped() {
        stopDictation()

        if state?.running == true, !hasContent {
            actions.stop()
        } else {
            actions.send(mode)
        }
    }

    private func recolor() {
        surface.backgroundColor = .r4(\.panel)
        surface.layer.borderColor = UIColor.r4(\.line).resolvedColor(with: traitCollection).cgColor
        attach.tintColor = .r4(\.muted)
        showMic(listening: dictation.isListening)
        state.map(styleAction)
    }
}
