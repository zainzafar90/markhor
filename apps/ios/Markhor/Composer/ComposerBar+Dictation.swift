import UIKit

extension ComposerBar {
    func buildMic() {
        mic.setImage(LucideIcon.mic.image, for: .normal)
        mic.widthAnchor.constraint(equalToConstant: 36).isActive = true
        mic.heightAnchor.constraint(equalToConstant: 36).isActive = true
        showMic(listening: false)
        mic.addAction(UIAction { [weak self] _ in self?.micTapped() }, for: .touchUpInside)
        dictation.onTranscript = { [weak self] in self?.dictated($0) }
        dictation.onChange = { [weak self] in self?.micChanged(listening: $0, message: $1) }
    }

    func showMic(listening: Bool) {
        mic.tintColor = listening ? .r4(\.accent) : .r4(\.muted)
        mic.accessibilityLabel = listening ? "Stop dictation" : "Dictate"
    }

    private func micTapped() {
        Haptics.tick()

        if !dictation.isListening {
            let range = field.selectedRange
            let text = field.text as NSString

            dictationSplit = (text.substring(to: range.location), text.substring(from: range.location + range.length))
            field.becomeFirstResponder()
        }

        dictation.toggle()
    }

    private func micChanged(listening: Bool, message: String?) {
        showMic(listening: listening)
        voiceNote = message
        noticeLabel.text = message
        noticeLabel.isHidden = message == nil
    }

    private func dictated(_ transcript: String) {
        let merged = DictationMerge.apply(prefix: dictationSplit.prefix, suffix: dictationSplit.suffix, transcript: transcript)

        field.text = merged.text
        field.selectedRange = NSRange(location: merged.caret, length: 0)
        actions.edit(merged.text)
    }
}
