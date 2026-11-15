/* Derived from Zeron (MIT, © 2026 Wing) */
import UIKit

final class ComposerBar: UIView, UITextViewDelegate {
    var actions: ComposerActions
    let field = ComposerTextView()
    let queue = ComposerQueueView()
    let closing = ComposerClosingBox()
    let cacheNotice = ComposerCacheNotice()
    let artifacts = ChatArtifactsChip()
    let suggestions = ComposerSuggestView()
    let noticeLabel = UILabel()
    let setAside = UIButton(type: .system)
    let strip = ComposerStagedStrip()
    let mentions = ComposerMentionStrip()
    let quick = ComposerQuickRow()
    let surface = GlassSurface(.rounded(GlassMetrics.cardRadius))
    let bottomRow = UIStackView()
    let attach = ComposerRoundButton()
    let mic = ComposerRoundButton()
    let send = ComposerSendButton()
    let dictation = ComposerDictation()
    var dictationSplit = (prefix: "", suffix: "")
    var voiceNote: String?
    let model = ComposerModelChip()
    let modeChip = ComposerModeChip()
    private var mode: SendMode = .queue
    private var state: ComposerState?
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

    func show(_ next: ComposerState, staged: [StagedAttachment], settings: ChatSettingsView, text: String, quickAllowed: Bool, notice: String?, cacheNotice cacheView: CacheNoticeView?) {
        state = next
        self.quickAllowed = quickAllowed
        hasContent = !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || !staged.isEmpty

        if field.text != text {
            field.text = text
        }

        queue.show(next.queued)
        closing.show(next.closing)
        cacheNotice.show(cacheView)
        noticeLabel.text = notice ?? voiceNote
        noticeLabel.isHidden = noticeLabel.text == nil
        setAside.isHidden = !next.savedUnreadable
        strip.show(staged)
        mentions.show(text: text)
        model.show(ComposerLabels.pill(model: settings.modelLabel, effort: settings.effort), enabled: settings.canChange)
        pickMode(next)
        field.placeholderText = placeholder(next)
        refreshQuick()
    }

    func textViewDidChange(_ textView: UITextView) {
        dictation.stop(message: nil)
        field.refresh()
        mentions.show(text: textView.text)
        actions.edit(textView.text)
    }

    func textViewDidBeginEditing(_ textView: UITextView) {
        refreshQuick()
    }

    func textViewDidEndEditing(_ textView: UITextView) {
        refreshQuick()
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
            modeChip.show(mode: mode, steer: next.steer)
        } else {
            mode = next.defaultMode
            modeChip.show(mode: mode, steer: next.steer)
        }

        modeChip.isHidden = !next.running
        styleAction(next)
    }

    private func styleAction(_ next: ComposerState) {
        if next.running, !hasContent {
            send.show(.stop, enabled: !next.stopping && next.stopRunId != nil)
        } else {
            send.show(next.running ? (mode == .steer ? .steer : .queue) : .send, enabled: next.canSend)
        }
    }

    private func refreshQuick() {
        let showQuick = quickAllowed && field.isFirstResponder && !hasContent && state?.running == false && state?.closing == nil

        quick.isHidden = !showQuick
        state.map(pickMode)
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
        cacheNotice.compact = { [weak self] in self?.actions.compactFirst() }
        cacheNotice.sendAsIs = { [weak self] in self?.actions.sendWithoutCompacting() }
        cacheNotice.dismiss = { [weak self] in self?.actions.dismissCacheNotice() }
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
        attach.tintColor = .r4(\.muted)
        showMic(listening: dictation.isListening)
        state.map(styleAction)
    }
}
